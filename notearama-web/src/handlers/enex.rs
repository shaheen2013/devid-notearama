use actix_multipart::Multipart;
use actix_web::{web, HttpRequest, HttpResponse, Result};
use futures_util::TryStreamExt;
use uuid::Uuid;
use chrono::Utc;

use crate::db::query::{create_enex_import, get_user_enex_imports, update_enex_import_status, create_enex_processing_progress, get_enex_processing_progress as db_get_enex_processing_progress};
use crate::db::model::{EnexImport, EnexImportStatus, User, EnexProcessingProgress};
use crate::utilities::enex::{EnexParser};
use crate::utilities::enex_streaming::EnexProcessingJob;
use crate::utilities::evernote::{EvernoteToProcess, NotearamaNoteDocument};
use crate::utilities::redis_utils::get_session;
use crate::middleware::cookies::extract_http_cookie_val;
use crate::state::AppState;
use crate::error::NotearamaWebError;
use crate::utilities::client::ClientError;

pub async fn upload_enex_file(
    mut payload: Multipart,
    req: HttpRequest,
    state: web::Data<AppState>,
) -> Result<HttpResponse, NotearamaWebError> {
    // Get user session
    let sid: String = extract_http_cookie_val("sidarama", &req);
    let mut valkey_conn = state.redis_client.get_multiplexed_async_connection().await?;
    let session = get_session(&mut valkey_conn, &sid).await?;
    
    if session.id == Uuid::nil() {
        return Ok(HttpResponse::Unauthorized().finish());
    }

    let user: User = crate::db::query::get_user_by_id(&state.pg_pool, &session.id).await?;

    // Process multipart form data
    let mut filename = String::new();
    let mut file_content = Vec::new();

    while let Some(mut field) = payload.try_next().await? {
        if field.name() == "enex_file" {
            filename = field.content_disposition()
                .get_filename()
                .unwrap_or("unknown.enex")
                .to_string();

            // Validate file extension
            if !filename.to_lowercase().ends_with(".enex") {
                return Err(NotearamaWebError::Client(ClientError {
                    error: "Only .enex files are allowed".to_string(),
                    status: 400,
                }));
            }

            // Read file content
            while let Some(chunk) = field.try_next().await? {
                file_content.extend_from_slice(&chunk);
            }
        }
    }

    // Validate file size (e.g., max 500MB)
    if file_content.len() > 500 * 1024 * 1024 {
        return Err(NotearamaWebError::Client(ClientError {
            error: "File too large. Maximum size is 500MB".to_string(),
            status: 400,
        }));
    }

    // Create import record
    let import_id = Uuid::new_v4();
    let enex_import = EnexImport {
        id: import_id,
        user_id: user.id.unwrap_or_default(),
        filename: filename.clone(),
        file_size: file_content.len() as i64,
        status: serde_json::to_string(&EnexImportStatus::Uploaded)?,
        error_message: None,
        created_at: Utc::now().naive_utc(),
        updated_at: Utc::now().naive_utc(),
    };

    create_enex_import(&state.pg_pool, &enex_import).await?;

    // Create processing progress record
    let processing_progress = EnexProcessingProgress {
        import_id,
        status: "parsing".to_string(),
        notebooks_processed: 0,
        notes_processed: 0,
        total_notebooks: None,
        total_notes: None,
        current_notebook: None,
        error_message: None,
        started_at: Utc::now().naive_utc(),
        updated_at: Utc::now().naive_utc(),
    };
    create_enex_processing_progress(&state.pg_pool, &processing_progress).await?;

    // Save file to temporary location
    let temp_dir = std::env::temp_dir();
    let temp_filename = format!("enex_upload_{}.enex", import_id);
    let file_path = temp_dir.join(temp_filename);
    
    // Write file content to the temporary location
    tokio::fs::write(&file_path, &file_content).await.map_err(|e| NotearamaWebError::Client(ClientError {
        error: format!("Failed to write temporary file: {}", e),
        status: 500,
    }))?;
    
    let file_path_str = file_path.to_string_lossy().to_string();

    // Enqueue processing job using the shared job queue
    let job = EnexProcessingJob {
        import_id,
        user_id: user.id.unwrap_or_default(),
        file_path: file_path_str,
        filename: filename.clone(),
        file_size: file_content.len() as u64,
    };
    state.enex_job_queue.enqueue(job).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "import_id": import_id,
        "status": "uploaded",
        "message": "File uploaded successfully. Processing will begin shortly."
    })))
}

pub async fn get_enex_imports(
    req: HttpRequest,
    state: web::Data<AppState>,
) -> Result<HttpResponse, NotearamaWebError> {
    // Get user session
    let sid: String = extract_http_cookie_val("sidarama", &req);
    let mut valkey_conn = state.redis_client.get_multiplexed_async_connection().await?;
    let session = get_session(&mut valkey_conn, &sid).await?;
    
    if session.id == Uuid::nil() {
        return Ok(HttpResponse::Unauthorized().finish());
    }

    let imports = get_user_enex_imports(&state.pg_pool, &session.id).await?;
    
    Ok(HttpResponse::Ok().json(imports))
}

pub async fn get_enex_processing_progress(
    req: HttpRequest,
    state: web::Data<AppState>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, NotearamaWebError> {
    // Get user session
    let sid: String = extract_http_cookie_val("sidarama", &req);
    let mut valkey_conn = state.redis_client.get_multiplexed_async_connection().await?;
    let session = get_session(&mut valkey_conn, &sid).await?;
    
    if session.id == Uuid::nil() {
        return Ok(HttpResponse::Unauthorized().finish());
    }

    let _import_id = path.into_inner();
    
    // Get processing progress
    let progress = db_get_enex_processing_progress(&state.pg_pool, &_import_id).await?;
    
    if let Some(progress) = progress {
        Ok(HttpResponse::Ok().json(progress))
    } else {
        Ok(HttpResponse::NotFound().finish())
    }
}

async fn process_enex_file(
    state: web::Data<AppState>,
    import_id: Uuid,
    file_content: Vec<u8>,
    user: User,
) -> Result<(), NotearamaWebError> {
    // Update status to parsing
    update_enex_import_status(&state.pg_pool, &import_id, 
        EnexImportStatus::Parsing).await?;

    // Convert bytes to string
    let content = String::from_utf8(file_content)
        .map_err(|e| NotearamaWebError::Client(ClientError {
            error: format!("Invalid UTF-8 content: {}", e),
            status: 400,
        }))?;

    // Parse ENEX file
    let parser = EnexParser::new(content);
    let notebooks = parser.parse()
        .map_err(|e| NotearamaWebError::Client(ClientError {
            error: format!("ENEX parsing failed: {:?}", e),
            status: 400,
        }))?;

    // Update status to processing
    update_enex_import_status(&state.pg_pool, &import_id, 
        EnexImportStatus::Processing).await?;

    // Process each notebook
    for notebook in notebooks {
        process_enex_notebook(&state, &user, &notebook).await?;
    }

    // Mark as completed
    update_enex_import_status(&state.pg_pool, &import_id, 
        EnexImportStatus::Completed).await?;

    Ok(())
}

async fn process_enex_notebook(
    state: &web::Data<AppState>,
    user: &User,
    notebook: &crate::db::model::EnexNotebook,
) -> Result<(), NotearamaWebError> {
    // Convert ENEX notebook to submission format
    let submission_id = Uuid::new_v4();
    
    // Create submission record
    let submission = crate::db::model::Submission {
        id: submission_id,
        user_id: user.id.unwrap_or_default(),
        title: notebook.name.clone(),
        total_notes: notebook.notes.len() as i32,
        created_at: crate::utilities::conversion::millis_to_timestamp(notebook.created)?,
        updated_at: crate::utilities::conversion::millis_to_timestamp(notebook.updated)?,
    };

    crate::db::query::create_submission(&state.pg_pool, &submission).await?;

    // Process each note
    for enex_note in &notebook.notes {
        process_enex_note(state, &submission_id, enex_note).await?;
    }

    Ok(())
}

async fn process_enex_note(
    state: &web::Data<AppState>,
    submission_id: &Uuid,
    enex_note: &crate::db::model::EnexNote,
) -> Result<(), NotearamaWebError> {
    // Convert ENEX note to EvernoteToProcess format
    let note_id = Uuid::new_v4();
    
    // Create a mock Evernote Note struct for processing
    let mock_note = create_mock_evernote_note(enex_note)?;
    let note_to_process = EvernoteToProcess::new(&mock_note);
    
    // Use existing Evernote processing logic
    let mut document_to_process = NotearamaNoteDocument::new(&note_to_process.content);
    document_to_process.remove_tags();
    document_to_process.transform_todos();
    document_to_process.process_codeblocks();

    // Process resources if any
    if let Some(resources) = &note_to_process.resources {
        document_to_process.process_attachments_and_media(resources, &state.antivirus, &state.aws_s3).await?;
    }

    document_to_process.process_data_url_elements(&state.aws_s3).await?;
    document_to_process.process_evernote_internal_links();

    // Create submitted note record
    let submitted_note = crate::utilities::evernote::SubmittedNote {
        id: note_id,
        title: enex_note.title.clone(),
        content: format!("{:?}", document_to_process.root),
        snippet: generate_snippet(&format!("{:?}", document_to_process.root)),
        created: enex_note.created as i64,
        updated: enex_note.updated as i64,
        notebook_guid: *submission_id,
        css_file_url: None,
        css_file_hash: None,
        note_url: format!("/note/{}", note_id),
    };

    crate::db::query::create_submitted_note(&state.pg_pool, &submitted_note, submission_id).await?;

    Ok(())
}

fn create_mock_evernote_note(enex_note: &crate::db::model::EnexNote) -> Result<evernote::types::Note, NotearamaWebError> {
    use evernote::types::{Note, Data};
    
    // Convert ENEX resources to Evernote resources
    let mut resources = Vec::new();
    if let Some(enex_resources) = &enex_note.resources {
        for enex_resource in enex_resources {
            let data = Data {
                body_hash: Some(enex_resource.data.clone().into_bytes()),
                size: Some(enex_resource.data.len() as i32),
                body: Some(enex_resource.data.clone().into_bytes()),
            };
            
            let resource = evernote::types::Resource {
                guid: Some(Uuid::new_v4().to_string()),
                note_guid: Some(enex_note.guid.clone()),
                data: Some(data),
                mime: Some(enex_resource.mime_type.clone()),
                width: enex_resource.width.map(|w| w as i16),
                height: enex_resource.height.map(|h| h as i16),
                duration: enex_resource.duration.map(|d| d as i16),
                active: Some(true),
                recognition: None,
                attributes: None,
                update_sequence_num: Some(1),
                alternate_data: None,
            };
            resources.push(resource);
        }
    }

    let note = Note {
        guid: Some(enex_note.guid.clone()),
        title: Some(enex_note.title.clone()),
        content: Some(enex_note.content.clone()),
        content_hash: Some(format!("{:x}", md5::compute(&enex_note.content)).into_bytes()),
        content_length: Some(enex_note.content.len() as i32),
        created: Some(enex_note.created as i64),
        updated: Some(enex_note.updated as i64),
        deleted: Some(0),
        active: Some(true),
        update_sequence_num: Some(1),
        notebook_guid: Some(Uuid::new_v4().to_string()),
        tag_guids: None,
        resources: if resources.is_empty() { None } else { Some(resources) },
        attributes: None,
        tag_names: None,
        shared_notes: None,
        restrictions: None,
        limits: None,
    };

    Ok(note)
}

fn generate_snippet(content: &str) -> String {
    // Simple snippet generation - extract first 200 characters of text
    let text_content = html2text::from_read(content.as_bytes(), 200);
    let snippet = text_content.lines().next().unwrap_or("").to_string();
    
    if snippet.len() > 200 {
        format!("{}...", &snippet[..197])
    } else {
        snippet
    }
}
