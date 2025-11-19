use actix_web::{http::StatusCode, web};
use chrono::{NaiveDateTime, Utc};
use evernote::errors::EDAMSystemException;
use evernote::note_store::NotesMetadataList;
use evernote::types::Note;
use regex::Regex;
use sqlx::{Pool, Postgres};
use std::str::FromStr;
use uuid::Uuid;

use log::error;

use crate::config_env::NOTEARAMA_SALT_STRING;
use crate::data::ProfileData;
use crate::db::model::{NotearamaNote, NotearamaNotebook, NotebookJoinNoteRow, NotebookWithNotes, Sitemap, SubmissionQueryResponse, SubmissionQueryResponses, UserNotebookRating, UserNoteRating, NewUserNotebookRating, NewUserNoteRating};
use crate::error::{NotearamaWebError};
use crate::state::AppState;
use crate::utilities::auth::hash_password;
use crate::utilities::client::ClientError;
use crate::utilities::conversion::millis_to_timestamp;
use crate::utilities::evernote::{remove_invalid_self_closing_tags, sanitize_html_fragment, EvernoteToProcess, SubmittedNote, NotearamaNoteDocument, NotearamaNoteStoreSyncClient, NotebookForList};
use crate::utilities::oauth::{generate_public_id, EvernoteAccessToken, EvernoteOauth1aAccessTokenResponse};


use super::model::{NewUser, User};


// USERS //////////////////////////////////////////////////////////////////////


pub async fn get_user_by_username(pool: &Pool<Postgres>, username: &str) -> Result<User, NotearamaWebError> {
  let record = sqlx::query_as!(User, "SELECT * FROM users WHERE username = $1", username)
    .fetch_one(pool)
    .await?;

  Ok(record)
}

pub async fn create_new_user(pool: &Pool<Postgres>, email: &str, pass: String) -> Result<Uuid, NotearamaWebError> {
  // Generate UUID for user.
  let uuid: Uuid = Uuid::new_v4();
  
  // Create a username
  let username: String = generate_public_id(&uuid, &(*NOTEARAMA_SALT_STRING));

  // Hash password
  let password: String = hash_password(pass)?;
  
  let sitemap: Option<&str> = None;
  let result = sqlx::query!(
    "INSERT INTO users (id, email, email_verified, password, username, role_id, sitemap, first_name, last_name) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING id",
    uuid,
    email,
    false,
    password,
    &username,
    1,
    sitemap,
    "New",
    "User"    
  )
  .fetch_one(pool)
  .await;

  //  .await.map_err( |_| NotearamaWebError::Client(ClientError { error: "Something went wrong when attempting to sign you up.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() }))?;
  //  Ok(result.id)

  match result {
    Ok(res) => Ok(res.id),
    Err(e) => {
      // Log the actual error for debugging
      error!("Failed to create new user: {}", e);
      error!("User details - Email: {}, Username: {}, UUID: {}", email, username, uuid);
      Err(NotearamaWebError::Client(ClientError { 
        error: "Something went wrong when attempting to sign you up.".to_string(), 
        status: StatusCode::BAD_REQUEST.as_u16() 
      }))
    },
  }
}


pub async fn create_new_user_oauth(pool: &Pool<Postgres>, new: &NewUser) -> Result<Uuid, NotearamaWebError> {  
  let sitemap: Option<&str> = None;
  let result = sqlx::query!(
    "INSERT INTO users (id, email, email_verified, password, username, role_id, sitemap, first_name, last_name) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING id",
    new.id,
    new.email,
    new.email_verified,
    new.password,
    new.username,
    new.role_id,
    sitemap,
    new.first_name,
    new.last_name,
  )
  .fetch_one(pool)
  .await;

  match result {
    Ok(res) => {
      return Ok(res.id);
    },
    Err(e) => {
      eprintln!("OAUTH ERR: {}", e.to_string());
      return Err(NotearamaWebError::Client(ClientError { error: "Something went wrong when attempting to sign you up.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() }));
    },
  }
}


pub async fn get_user_by_email(pool: &Pool<Postgres>, email: &str) -> Result<User, sqlx::Error> {
  let record = sqlx::query_as!(User, "SELECT * FROM users WHERE email = $1", &email)
    .fetch_one(pool)
    .await?;

  Ok(record)
}


pub async fn get_user_by_id(pool: &Pool<Postgres>, id: &Uuid) -> Result<User, NotearamaWebError> {
  let record = sqlx::query_as!(User, "SELECT * FROM users WHERE id = $1", id)
    .fetch_one(pool)
    .await?;

  Ok(record)
}


pub async fn update_user_password(pool: &Pool<Postgres>, email: &str, pass: &str) -> Result<u64, NotearamaWebError> {
  let password_hash: String = hash_password(pass.to_string())?;
  let now: NaiveDateTime = Utc::now().naive_utc();
  let record = sqlx::query!(
    r#"UPDATE users SET password = $1, updated_at = $2 WHERE email = $3"#,
    password_hash,
    now,
    email,
  )
  .execute(pool)
  .await?;

  Ok(record.rows_affected())
}


pub async fn verify_user_email(pool: &Pool<Postgres>, email: &str) -> Result<u64, NotearamaWebError> {
  let now: NaiveDateTime = Utc::now().naive_utc();
  let record = sqlx::query!(
    r#"UPDATE users SET email_verified = $1, updated_at = $2 WHERE email = $3;"#,
    true,
    now,
    email,
  )
  .execute(pool)
  .await?;

  Ok(record.rows_affected())
}


pub async fn update_user_profile(user: &ProfileData, user_id: &Uuid, pool: &Pool<Postgres>) -> Result<(), NotearamaWebError> {
    // Create a timestamp for the updated_at column. 
    let now: NaiveDateTime = Utc::now().naive_utc();

    // Start building the base query
    let mut query: String = String::from("UPDATE users SET ");
    let mut params: Vec<String> = Vec::new();
    let mut param_count: u8 = 1;

    // Conditionally add fields to update query.
    if let Some(fname) = &user.first_name {
        query.push_str(&format!("first_name = ${}, ", param_count));
        params.push(fname.clone());
        param_count += 1;
    }
    if let Some(lname) = &user.last_name {
        query.push_str(&format!("last_name = ${}, ", param_count));
        params.push(lname.clone());
        param_count += 1;
    }
    if let Some(phone) = &user.phone {
        query.push_str(&format!("phone = ${}, ", param_count));
        params.push(phone.clone());
        param_count += 1;
    }
    if let Some(mobile) = &user.mobile {
        query.push_str(&format!("mobile = ${}, ", param_count));
        params.push(mobile.clone());
        param_count += 1;
    }
    if let Some(country) = &user.country {
        query.push_str(&format!("country = ${}, ", param_count));
        params.push(country.clone());
        param_count += 1;
    }
    if let Some(state) = &user.state {
        query.push_str(&format!("state = ${}, ", param_count));
        params.push(state.clone());
        param_count += 1;
    }
    if let Some(city) = &user.city {
        query.push_str(&format!("city = ${}, ", param_count));
        params.push(city.clone());
        param_count += 1;
    }

    // If no fields were added, return an error
    if params.is_empty() {
        return Err(NotearamaWebError::Client( ClientError { error: "Empty dataset.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() }));
    }

    // We always update this column.
    query.push_str(&format!("updated_at = ${}, ", param_count));
    param_count += 1;

    // Remove the trailing comma and add the WHERE clause
    query.pop(); // Remove last space
    query.pop(); // Remove last comma
    query.push_str(&format!(" WHERE id = ${}", param_count));
    // params.push(user_id.to_string());

    // Dynamically bind the parameters to the query
    let mut query_builder = sqlx::query(&query);

    for param in params.iter() {
        query_builder = query_builder.bind(param);
    }

    // Bind the update timestamp and user id
    query_builder = query_builder.bind(now);
    query_builder = query_builder.bind(user_id);

    // Execute the query
    query_builder.execute(pool).await?;

    Ok(())
}


///////////////////////////////////////////////////////////////////////////////


// CATEGORIES /////////////////////////////////////////////////////////////////////////////////////




///////////////////////////////////////////////////////////////////////////////////////////////////




// EVERNOTE ///////////////////////////////////////////////////////////////////////////////////////

pub async fn create_new_ev_token(pool: &Pool<Postgres>, token: &EvernoteAccessToken, id: &Uuid) -> Result<(), NotearamaWebError> {
  sqlx::query!("INSERT INTO evernote_tokens (user_id, oauth_token, oauth_token_secret, edam_shard, edam_user_id, edam_expires, edam_note_store_url, edam_web_api_url_prefix) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    id,
    token.oauth_token,
    token.oauth_token_secret,
    token.edam_shard,
    token.edam_user_id,
    token.edam_expires,
    token.edam_note_store_url,
    token.edam_web_api_url_prefix,
  )
  .execute(pool)
  .await?;

  Ok(())
}

pub async fn get_ev_token(pool: &Pool<Postgres>, id: &Uuid) -> Result<EvernoteAccessToken, NotearamaWebError> {
  let token = sqlx::query_as!(EvernoteOauth1aAccessTokenResponse, "SELECT oauth_token, oauth_token_secret, edam_shard, edam_user_id, edam_expires, edam_note_store_url, edam_web_api_url_prefix FROM evernote_tokens WHERE user_id = $1", id)
    .fetch_one(pool)
    .await?;

  Ok(token.to_access_token()?)
}

pub async fn delete_ev_token(pool: &Pool<Postgres>, id: &Uuid) -> Result<u64, NotearamaWebError> {
  let record = sqlx::query!(
    r#"DELETE FROM evernote_tokens WHERE user_id = $1;"#,
    id,
  )
  .execute(pool)
  .await?;

  Ok(record.rows_affected())
}


pub async fn create_evernote_submission(evernote_client: &mut NotearamaNoteStoreSyncClient, state: &web::Data<AppState>, notebook: &NotebookForList, notes_metadata: &NotesMetadataList, user: &User) -> Result<Uuid, NotearamaWebError> {
  // We shall perform this labyrinthine set of database writes as a transaction to ensure consistency.
  let mut tx= state.pg_pool.begin().await?;

  // Create an entry for the notebook in submissions and save the id of that new record.
  let created: NaiveDateTime = millis_to_timestamp(notebook.platform_created)?;
  let updated: NaiveDateTime  = millis_to_timestamp(notebook.platform_updated)?;

  let id = Uuid::from_str(&notebook.guid)?;
  let notebook_result = sqlx::query!("INSERT INTO submissions (id, user_id, title, total_notes, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6) returning id",
    id,
    user.id,
    notebook.name,
    notes_metadata.total_notes,
    created,
    updated
  )
  .fetch_one(&mut *tx)
  .await?;

  // Now fetch and process all notes in the notebook.
  for note_data in &notes_metadata.notes {
    let retreived_note_res = evernote_client.get_note(&state.http, &note_data.guid).await;

    if let Err(thrift::Error::User(err)) = &retreived_note_res {
      if let Some(sys_ex) = err.downcast_ref::<EDAMSystemException>() {
          eprintln!(
              "EDAMSystemException: code = {:?}, message = {:?}, rate limit = {:?}",
              sys_ex.error_code,
              sys_ex.message,
              sys_ex.rate_limit_duration
          );
      } else {
          eprintln!("Unknown user exception: {:?}", err);
      }
    }

    let retreived_note: Note = retreived_note_res.as_ref().unwrap().clone();
    // Process note
    let note_to_process: EvernoteToProcess = EvernoteToProcess::new(&retreived_note);
    let mut document_to_process: NotearamaNoteDocument = NotearamaNoteDocument::new(&note_to_process.content);
  
    document_to_process.remove_tags();
    document_to_process.transform_todos();
    document_to_process.process_codeblocks();


    if let Some(resources) = &note_to_process.resources {
      document_to_process.process_attachments_and_media(resources, &state.antivirus, &state.aws_s3).await?;
    }

    document_to_process.process_data_url_elements(&state.aws_s3).await?;
    document_to_process.process_evernote_internal_links(); // NEW URL:
    document_to_process.ensure_links_open_in_new_tab();

    let (css_filename, css_integrity) = document_to_process.generate_css_file_from_inline_styles(&state.antivirus, &state.aws_s3).await?;
  
    let mut note_content: String = document_to_process.dom_to_content_div();
    note_content = note_content.replace('\u{00A0}', "&nbsp;");
    note_content = remove_invalid_self_closing_tags(&note_content);

    let snippet: String = match extract_first_snippet(&note_content) {
      Some(s) => s.clone(),
      None => "".to_string(),
    };

    // Generate the note url
    let new_note_url = format!("http://localhost:6001/{}/notebook/{}/note/{}", &user.username.as_ref().unwrap(), notebook.guid, note_to_process.guid.to_string());

    // Build a note instance to pass to the create call.
    let notearama_note = SubmittedNote {
      id: note_to_process.guid,
      notebook_guid: note_to_process.notebook_guid,
      title: note_to_process.title.clone(),
      snippet,
      created: note_to_process.created,
      updated: note_to_process.updated,
      note_url: new_note_url,
      css_file_url: css_filename,
      css_file_hash: css_integrity,
      content: note_content,
    };

    // Call create note instance.
    let _note_result = sqlx::query!("INSERT INTO submitted_notes (id, notebook_id, title, snippet, content, css_file_url, css_file_hash, note_url, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) returning id",
      notearama_note.id,
      notebook_result.id,
      notearama_note.title,
      notearama_note.snippet,
      notearama_note.content,
      notearama_note.css_file_url,
      notearama_note.css_file_hash,
      notearama_note.note_url,
      created,
      updated
    )
    .fetch_one(&mut *tx)
    .await?;

  }

  tx.commit().await?;

  Ok(notebook_result.id)
}

pub async fn get_user_submissions(pool: &Pool<Postgres>, id: &Uuid) -> Result<SubmissionQueryResponses, NotearamaWebError> {
  let submissions: Vec<SubmissionQueryResponse> = sqlx::query_as!(SubmissionQueryResponse, "SELECT id, user_id, title, total_notes, created_at, updated_at FROM submissions WHERE user_id = $1", id)
    .fetch_all(pool)
    .await?;

  Ok(SubmissionQueryResponses { submissions })
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// NOTEBOOKS //////////////////////////////////////////////////////////////////////////////////////


pub async fn get_all_user_notebooks_by_user_id(pool: &Pool<Postgres>, user_id: &Uuid) -> Result<Vec<NotearamaNotebook>, NotearamaWebError> {
  let notebooks = sqlx::query_as!(NotearamaNotebook, "SELECT * FROM notebooks WHERE user_id = $1;", user_id)
  .fetch_all(pool)
  .await?;

  Ok(notebooks)
}

pub async fn get_featured_notebooks(pool: &Pool<Postgres>) -> Result<Vec<NotearamaNotebook>, NotearamaWebError> {
  let featured = sqlx::query_as!(NotearamaNotebook, "SELECT * FROM notebooks WHERE featured = true")
  .fetch_all(pool)
  .await?;

  Ok(featured)
}

pub async fn get_most_read_notebooks(pool: &Pool<Postgres>) -> Result<Vec<NotearamaNotebook>, NotearamaWebError> {
  let notebooks = sqlx::query_as!(NotearamaNotebook, "SELECT * FROM notebooks ORDER BY views DESC NULLS LAST, created_at DESC")
  .fetch_all(pool)
  .await?;

  Ok(notebooks)
}

pub async fn get_highest_rated_notebooks(pool: &Pool<Postgres>) -> Result<Vec<NotearamaNotebook>, NotearamaWebError> {
  let notebooks = sqlx::query_as!(NotearamaNotebook, "SELECT * FROM notebooks WHERE rating > 0 ORDER BY rating DESC, views DESC NULLS LAST")
  .fetch_all(pool)
  .await?;

  Ok(notebooks)
}

pub async fn get_new_arrivals_notebooks(pool: &Pool<Postgres>) -> Result<Vec<NotearamaNotebook>, NotearamaWebError> {
  let notebooks = sqlx::query_as!(NotearamaNotebook, "SELECT * FROM notebooks ORDER BY created_at DESC")
  .fetch_all(pool)
  .await?;

  Ok(notebooks)
}

pub async fn get_category_counts(pool: &Pool<Postgres>) -> Result<Vec<(i32, i64)>, NotearamaWebError> {
  let counts = sqlx::query!(
    "SELECT category, COUNT(*) as count FROM notebooks GROUP BY category ORDER BY category"
  )
  .fetch_all(pool)
  .await?;

  let result: Vec<(i32, i64)> = counts
    .into_iter()
    .map(|row| (row.category, row.count.unwrap_or(0)))
    .collect();

  Ok(result)
}

pub async fn get_notebooks_by_category_id_alphabetical(pool: &Pool<Postgres>, category_id: i32) -> Result<Vec<NotearamaNotebook>, NotearamaWebError> {
  let notebooks = sqlx::query_as!(NotearamaNotebook, "SELECT * FROM notebooks WHERE category = $1 ORDER BY title ASC", category_id)
  .fetch_all(pool)
  .await?;

  Ok(notebooks)
}


pub async fn get_notebooks_by_category_id(pool: &Pool<Postgres>, category_id: i32, offset: i64, limit: i64) -> Result<Vec<NotearamaNotebook>, NotearamaWebError> {
  let notebooks = sqlx::query_as!(NotearamaNotebook, "SELECT * FROM notebooks WHERE category = $1 ORDER BY created_at DESC LIMIT $2 OFFSET $3;", category_id, limit, offset)
  .fetch_all(pool)
  .await?;

  Ok(notebooks)
}


pub async fn get_notebook_and_notes_by_notebook_id(pool: &Pool<Postgres>, notebook_id: &Uuid) -> Result<NotebookWithNotes, NotearamaWebError> {
  let rows: Vec<NotebookJoinNoteRow> = sqlx::query_as!(NotebookJoinNoteRow,
    "SELECT 
    -- notebook fields
    n.id AS notebook_id,
    n.user_id,
    n.category AS category_id,
    n.featured,
    n.views AS notebook_views,
    n.rating AS notebook_rating,
    n.title AS notebook_title,
    n.notebook_url,
    n.total_notes,
    n.platform_created_at AS platform_created_at_notebook,
    n.platform_updated_at AS platform_updated_at_notebook,
    n.created_at AS created_at_notebook,
    n.updated_at AS updated_at_notebook,

    -- note fields
    no.id AS note_id,
    no.notebook_id AS note_notebook_id,
    no.views AS note_views,
    no.rating AS note_rating,
    no.title AS note_title,
    no.content,
    no.snippet,
    no.css_file_url,
    no.css_file_hash,
    no.note_url,
    no.platform_created_at AS platform_created_at_note,
    no.platform_updated_at AS platform_updated_at_note,
    no.created_at,
    no.updated_at

    FROM notebooks n
    JOIN notes no ON no.notebook_id = n.id
    WHERE n.id = $1
    ORDER BY no.created_at ASC",
    notebook_id
  )
  .fetch_all(pool)
  .await?;

  if rows.is_empty() {
    return Err(NotearamaWebError::ActixServer("No rows returned!".to_string()));
  }

  let notebook = NotearamaNotebook {
      id: rows[0].notebook_id,
      user_id: rows[0].user_id,
      category: rows[0].category_id,
      featured: rows[0].featured,
      title: rows[0].notebook_title.clone(),
      notebook_url: rows[0].notebook_url.clone(),
      views: rows[0].notebook_views,
      rating: rows[0].notebook_rating,
      total_notes: rows[0].total_notes,
      platform_created_at: rows[0].platform_created_at_notebook,
      platform_updated_at: rows[0].platform_updated_at_notebook,
      created_at: rows[0].created_at_notebook,
      updated_at: rows[0].updated_at_notebook,
  };

  let notes = rows.into_iter().map(|r| NotearamaNote {
      id: r.note_id,
      notebook_id: r.note_notebook_id,
      views: r.note_views,
      rating: r.note_rating,
      title: r.note_title,
      content: r.content,
      snippet: r.snippet,
      css_file_url: r.css_file_url,
      css_file_hash: r.css_file_hash,
      note_url: r.note_url,
      platform_created_at: r.platform_created_at_note,
      platform_updated_at: r.platform_updated_at_note,
      created_at: r.created_at,
      updated_at: r.updated_at,
  }).collect();

  Ok(NotebookWithNotes { notebook, notes })
}


///////////////////////////////////////////////////////////////////////////////////////////////////



// NOTES //////////////////////////////////////////////////////////////////////////////////////////


pub async fn get_all_user_notes_by_user_id(pool: &Pool<Postgres>, user_id: &Uuid) -> Result<Vec<NotearamaNote>, NotearamaWebError> {
    let notes = sqlx::query_as!(
        NotearamaNote,
        r#"
        SELECT
            n.id,
            n.notebook_id,
            n.views,
            n.rating,
            n.title,
            n.content,
            n.snippet,
            n.css_file_url,
            n.css_file_hash,
            n.note_url,
            n.platform_created_at,
            n.platform_updated_at,
            n.created_at,
            n.updated_at
        FROM
            notes n
        INNER JOIN
            notebooks nb ON n.notebook_id = nb.id
        WHERE
            nb.user_id = $1
        "#,
        user_id
    )
    .fetch_all(pool)
    .await?;

    Ok(notes)
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// SITEMAPS ///////////////////////////////////////////////////////////////////////////////////////


pub async fn get_sitemap_by_user(pool: &Pool<Postgres>, user_id: &Uuid) -> Result<Sitemap, NotearamaWebError> {
  let sitemap: Sitemap = sqlx::query_as!(Sitemap, "SELECT * FROM sitemaps WHERE user_id = $1", user_id)
  .fetch_one(pool)
  .await?;

  Ok(sitemap)
}

pub async fn get_all_user_sitemaps(pool: &Pool<Postgres>) -> Result<Vec<String>, NotearamaWebError> {
  let raw_results: Vec<Option<String>> = sqlx::query_scalar!(
      r#"
      SELECT sitemap FROM users WHERE sitemap IS NOT NULL
      "#
  )
  .fetch_all(pool)
  .await?;

  let results: Vec<String> = raw_results.into_iter().filter_map(|s| s).collect();
  Ok(results)
}

pub async fn get_sitemap_by_username(pool: &Pool<Postgres>, username: &str) -> Result<Option<String>, NotearamaWebError> {
  let sitemap_res: Option<String> = sqlx::query_scalar!(
      r#"
      SELECT s.sitemap
      FROM sitemaps s
      JOIN users u ON s.user_id = u.id
      WHERE u.username = $1
      "#,
      username
  )
  .fetch_one(pool)
  .await?;

  Ok(sitemap_res)
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// FUNCTIONS //////////////////////////////////////////////////////////////////////////////////////

fn extract_first_snippet(html: &str) -> Option<String> {
    // Regex to match text between tags
    let re = Regex::new(r">([^<]{10,}?)<").unwrap(); // 10+ chars to avoid noise

    for cap in re.captures_iter(html) {
        let snippet = cap[1].trim();
        if !snippet.is_empty() {
            return Some(snippet.to_string());
        }
    }

    None
}

// VIEW COUNT FUNCTIONS //////////////////////////////////////////////////////////////////////////////

pub async fn increment_notebook_views(pool: &Pool<Postgres>, notebook_id: &Uuid) -> Result<(), NotearamaWebError> {
    sqlx::query!(
        "UPDATE notebooks SET views = COALESCE(views, 0) + 1 WHERE id = $1",
        notebook_id
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn increment_note_views(pool: &Pool<Postgres>, note_id: &Uuid) -> Result<(), NotearamaWebError> {
  sqlx::query!(
    "UPDATE notes SET views = COALESCE(views, 0) + 1 WHERE id = $1",
    note_id
  )
  .execute(pool)
  .await?;

  Ok(())
}

// USER RATING FUNCTIONS //////////////////////////////////////////////////////////////////////////

pub async fn upsert_user_notebook_rating(pool: &Pool<Postgres>, rating: &NewUserNotebookRating) -> Result<UserNotebookRating, NotearamaWebError> {
  let result = sqlx::query_as!(
    UserNotebookRating,
    r#"
    INSERT INTO user_notebook_rating (user_id, notebook_id, rating)
    VALUES ($1, $2, $3)
    ON CONFLICT (user_id, notebook_id)
    DO UPDATE SET 
      rating = EXCLUDED.rating,
      updated_at = NOW()
    RETURNING user_id, notebook_id, rating, created_at, updated_at
    "#,
    rating.user_id,
    rating.notebook_id,
    rating.rating
  )
  .fetch_one(pool)
  .await?;

  Ok(result)
}

pub async fn upsert_user_note_rating(pool: &Pool<Postgres>, rating: &NewUserNoteRating) -> Result<UserNoteRating, NotearamaWebError> {
  let result = sqlx::query_as!(
    UserNoteRating,
    r#"
    INSERT INTO user_note_rating (user_id, note_id, rating)
    VALUES ($1, $2, $3)
    ON CONFLICT (user_id, note_id)
    DO UPDATE SET 
      rating = EXCLUDED.rating,
      updated_at = NOW()
    RETURNING user_id, note_id, rating, created_at, updated_at
    "#,
    rating.user_id,
    rating.note_id,
    rating.rating
  )
  .fetch_one(pool)
  .await?;

  Ok(result)
}

pub async fn get_user_notebook_rating(pool: &Pool<Postgres>, user_id: &Uuid, notebook_id: &Uuid) -> Result<Option<UserNotebookRating>, NotearamaWebError> {
  let result = sqlx::query_as!(
    UserNotebookRating,
    "SELECT user_id, notebook_id, rating, created_at, updated_at FROM user_notebook_rating WHERE user_id = $1 AND notebook_id = $2",
    user_id,
    notebook_id
  )
  .fetch_optional(pool)
  .await?;

  Ok(result)
}

pub async fn get_user_note_rating(pool: &Pool<Postgres>, user_id: &Uuid, note_id: &Uuid) -> Result<Option<UserNoteRating>, NotearamaWebError> {
  let result = sqlx::query_as!(
    UserNoteRating,
    "SELECT user_id, note_id, rating, created_at, updated_at FROM user_note_rating WHERE user_id = $1 AND note_id = $2",
    user_id,
    note_id
  )
  .fetch_optional(pool)
  .await?;

  Ok(result)
}

pub async fn delete_user_notebook_rating(pool: &Pool<Postgres>, user_id: &Uuid, notebook_id: &Uuid) -> Result<(), NotearamaWebError> {
  sqlx::query!(
    "DELETE FROM user_notebook_rating WHERE user_id = $1 AND notebook_id = $2",
    user_id,
    notebook_id
  )
  .execute(pool)
  .await?;

  Ok(())
}

pub async fn delete_user_note_rating(pool: &Pool<Postgres>, user_id: &Uuid, note_id: &Uuid) -> Result<(), NotearamaWebError> {
  sqlx::query!(
    "DELETE FROM user_note_rating WHERE user_id = $1 AND note_id = $2",
    user_id,
    note_id
  )
  .execute(pool)
  .await?;

  Ok(())
}

pub async fn calculate_notebook_average_rating(pool: &Pool<Postgres>, notebook_id: &Uuid) -> Result<f64, NotearamaWebError> {
  let result = sqlx::query!(
    "SELECT AVG(rating) as avg_rating FROM user_notebook_rating WHERE notebook_id = $1",
    notebook_id
  )
  .fetch_one(pool)
  .await?;

  let avg_rating = result.avg_rating.unwrap_or(0.0);
  
  // Update the notebooks table with the calculated average
  sqlx::query!(
    "UPDATE notebooks SET rating = $1 WHERE id = $2",
    avg_rating,
    notebook_id
  )
  .execute(pool)
  .await?;

  Ok(avg_rating)
}

pub async fn calculate_note_average_rating(pool: &Pool<Postgres>, note_id: &Uuid) -> Result<f64, NotearamaWebError> {
  let result = sqlx::query!(
    "SELECT AVG(rating) as avg_rating FROM user_note_rating WHERE note_id = $1",
    note_id
  )
  .fetch_one(pool)
  .await?;

  let avg_rating = result.avg_rating.unwrap_or(0.0);
  
  // Update the notes table with the calculated average
  sqlx::query!(
    "UPDATE notes SET rating = $1 WHERE id = $2",
    avg_rating,
    note_id
  )
  .execute(pool)
  .await?;

  Ok(avg_rating)
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// ENEX IMPORTS //////////////////////////////////////////////////////////////////////////////////


pub async fn create_enex_import(pool: &Pool<Postgres>, import: &crate::db::model::EnexImport) -> Result<(), NotearamaWebError> {
  sqlx::query!(
    "INSERT INTO enex_imports (id, user_id, filename, file_size, status, error_message, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    import.id,
    import.user_id,
    import.filename,
    import.file_size,
    import.status,
    import.error_message,
    import.created_at.and_utc(),
    import.updated_at.and_utc()
  )
  .execute(pool)
  .await?;
  Ok(())
}

pub async fn update_enex_import_status(pool: &Pool<Postgres>, import_id: &Uuid, status: crate::db::model::EnexImportStatus) -> Result<(), NotearamaWebError> {
  let status_str = serde_json::to_string(&status)?;
  sqlx::query!(
    "UPDATE enex_imports SET status = $1, updated_at = NOW() WHERE id = $2",
    status_str,
    import_id
  )
  .execute(pool)
  .await?;
  Ok(())
}

pub async fn get_user_enex_imports(pool: &Pool<Postgres>, user_id: &Uuid) -> Result<Vec<crate::db::model::EnexImport>, NotearamaWebError> {
  let rows = sqlx::query!(
    "SELECT id, user_id, filename, file_size, status, error_message, created_at, updated_at FROM enex_imports WHERE user_id = $1 ORDER BY created_at DESC",
    user_id
  )
  .fetch_all(pool)
  .await?;

  let imports = rows.into_iter().map(|row| {
    crate::db::model::EnexImport {
      id: row.id,
      user_id: row.user_id,
      filename: row.filename,
      file_size: row.file_size,
      status: row.status,
      error_message: row.error_message,
      created_at: row.created_at.unwrap_or_default().naive_utc(),
      updated_at: row.updated_at.unwrap_or_default().naive_utc(),
    }
  }).collect();

  Ok(imports)
}

pub async fn create_submission(pool: &Pool<Postgres>, submission: &crate::db::model::Submission) -> Result<(), NotearamaWebError> {
  sqlx::query!(
    "INSERT INTO submissions (id, user_id, title, total_notes, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6)",
    submission.id,
    submission.user_id,
    submission.title,
    submission.total_notes,
    submission.created_at,
    submission.updated_at
  )
  .execute(pool)
  .await?;
  Ok(())
}

pub async fn create_submitted_note(pool: &Pool<Postgres>, submitted_note: &crate::utilities::evernote::SubmittedNote, submission_id: &Uuid) -> Result<(), NotearamaWebError> {
  sqlx::query!(
    "INSERT INTO submitted_notes (id, notebook_id, title, content, snippet, css_file_url, css_file_hash, note_url, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    submitted_note.id,
    submission_id,
    submitted_note.title,
    submitted_note.content,
    submitted_note.snippet,
    submitted_note.css_file_url,
    submitted_note.css_file_hash,
    submitted_note.note_url,
    Utc::now().naive_utc(),
    Utc::now().naive_utc()
  )
  .execute(pool)
  .await?;
  Ok(())
}

pub async fn create_enex_processing_progress(pool: &Pool<Postgres>, progress: &crate::db::model::EnexProcessingProgress) -> Result<(), NotearamaWebError> {
  sqlx::query!(
    "INSERT INTO enex_processing_progress (import_id, status, notebooks_processed, notes_processed, total_notebooks, total_notes, current_notebook, error_message, started_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    progress.import_id,
    progress.status,
    progress.notebooks_processed,
    progress.notes_processed,
    progress.total_notebooks,
    progress.total_notes,
    progress.current_notebook,
    progress.error_message,
    progress.started_at.and_utc(),
    progress.updated_at.and_utc()
  )
  .execute(pool)
  .await?;
  Ok(())
}

pub async fn update_enex_processing_progress(pool: &Pool<Postgres>, import_id: &Uuid, progress: &crate::db::model::EnexProcessingProgress) -> Result<(), NotearamaWebError> {
  sqlx::query!(
    "UPDATE enex_processing_progress SET status = $1, notebooks_processed = $2, notes_processed = $3, total_notebooks = $4, total_notes = $5, current_notebook = $6, error_message = $7, updated_at = $8 WHERE import_id = $9",
    progress.status,
    progress.notebooks_processed,
    progress.notes_processed,
    progress.total_notebooks,
    progress.total_notes,
    progress.current_notebook,
    progress.error_message,
    progress.updated_at.and_utc(),
    import_id
  )
  .execute(pool)
  .await?;
  Ok(())
}

pub async fn get_enex_processing_progress(pool: &Pool<Postgres>, import_id: &Uuid) -> Result<Option<crate::db::model::EnexProcessingProgress>, NotearamaWebError> {
  let row = sqlx::query!(
    "SELECT import_id, status, notebooks_processed, notes_processed, total_notebooks, total_notes, current_notebook, error_message, started_at, updated_at FROM enex_processing_progress WHERE import_id = $1",
    import_id
  )
  .fetch_optional(pool)
  .await?;

  if let Some(row) = row {
    Ok(Some(crate::db::model::EnexProcessingProgress {
      import_id: row.import_id,
      status: row.status,
      notebooks_processed: row.notebooks_processed,
      notes_processed: row.notes_processed,
      total_notebooks: row.total_notebooks,
      total_notes: row.total_notes,
      current_notebook: row.current_notebook,
      error_message: row.error_message,
      started_at: row.started_at.unwrap_or_default().naive_utc(),
      updated_at: row.updated_at.unwrap_or_default().naive_utc(),
    }))
  } else {
    Ok(None)
  }
}
