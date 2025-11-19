use std::collections::HashMap;
use std::io::Cursor;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::task;
use uuid::Uuid;
use chrono::{NaiveDateTime, Utc};
use quick_xml::events::{Event, BytesStart, BytesEnd, BytesText, BytesCData};
use quick_xml::Reader;
use serde::{Deserialize, Serialize};
use base64::{Engine as _, engine::general_purpose};
use md5::compute;

use crate::error::NotearamaWebError;
use crate::db::model::EnexResource;
use crate::metrics::Metrics;

// StreamingEnexNotebook struct removed - we now process all notes as a single submission

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamingEnexNote {
    pub guid: Uuid,
    pub title: String,
    pub content: String,
    pub created: u64,
    pub updated: u64,
    pub resources: Option<HashMap<String, EnexResource>>, // HashMap with content_hash as key
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingProgress {
    pub import_id: Uuid,
    pub status: ProcessingStatus,
    pub notebooks_processed: u32,
    pub notes_processed: u32,
    pub total_notebooks: Option<u32>,
    pub total_notes: Option<u32>,
    pub current_notebook: Option<String>,
    pub error_message: Option<String>,
    pub started_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProcessingStatus {
    Parsing,
    Processing,
    Completed,
    Failed(String),
}

pub struct StreamingEnexParser {
    reader: Reader<Cursor<Vec<u8>>>,
    buffer: Vec<u8>,
    current_note: Option<StreamingEnexNote>,
    current_resource: Option<EnexResource>,
    current_element: String,
    current_attributes: HashMap<String, String>,
    in_note: bool,
    in_resource: bool,
    in_content: bool,
    in_resource_attributes: bool,
    content_buffer: String,
    import_id: Uuid,
    progress_sender: Option<mpsc::UnboundedSender<ProcessingProgress>>,
    export_date: Option<u64>, // Track export date from en-export element
}

impl StreamingEnexParser {
    pub fn new(content: Vec<u8>) -> Self {
        let reader = Reader::from_reader(Cursor::new(content));
        Self {
            reader,
            buffer: Vec::new(),
            current_note: None,
            current_resource: None,
            current_element: String::new(),
            current_attributes: HashMap::new(),
            in_note: false,
            in_resource: false,
            in_content: false,
            in_resource_attributes: false,
            content_buffer: String::new(),
            import_id: Uuid::nil(),
            progress_sender: None,
            export_date: None,
        }
    }

    pub fn with_progress_sender(mut self, sender: mpsc::UnboundedSender<ProcessingProgress>) -> Self {
        self.progress_sender = Some(sender);
        self
    }

    pub fn with_import_id(mut self, import_id: Uuid) -> Self {
        self.import_id = import_id;
        self
    }

    pub async fn parse_streaming<F>(mut self, mut callback: F) -> Result<(), NotearamaWebError>
    where
        F: FnMut(Vec<StreamingEnexNote>, Option<u64>, String) -> Result<(), NotearamaWebError> + Send + 'static,
    {
        let mut buf = Vec::new();
        let mut all_notes = Vec::new();
        let mut event_count = 0u32;
        let filename = String::new();

        println!("ENEX: Starting streaming parse for import_id: {}", self.import_id);

        loop {
            event_count += 1;
            if event_count % 1000 == 0 {
                println!("ENEX: Processed {} events for import_id: {}", event_count, self.import_id);
            }
            
            match self.reader.read_event_into_async(&mut buf).await {
                Ok(Event::Start(ref e)) => {
                    self.handle_start_element(e).await?;
                }
                Ok(Event::End(ref e)) => {
                    let element_name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                    self.handle_end_element(e).await?;
                    
                    // If we completed a note, add it to our collection
                    if element_name == "note" {
                        if let Some(note) = self.current_note.take() {
                            println!("ENEX: Collected note '{}' for import_id: {}", note.title, self.import_id);
                            all_notes.push(note);
                            
                            // Update progress
                            if let Some(sender) = &self.progress_sender {
                                let progress = ProcessingProgress {
                                    import_id: self.import_id,
                                    status: ProcessingStatus::Processing,
                                    notebooks_processed: 1, // Single submission per ENEX file
                                    notes_processed: all_notes.len() as u32,
                                    total_notebooks: Some(1), // Single submission per ENEX file
                                    total_notes: Some(all_notes.len() as u32),
                                    current_notebook: Some("Processing notes...".to_string()),
                                    error_message: None,
                                    started_at: Utc::now().naive_utc(),
                                    updated_at: Utc::now().naive_utc(),
                                };
                                let _ = sender.send(progress);
                            }
                        }
                    }
                }
                Ok(Event::Text(ref e)) => {
                    self.handle_text(e).await?;
                }
                Ok(Event::CData(e)) => {
                    self.handle_cdata(&e).await?;
                }
                Ok(Event::Eof) => {
                    println!("ENEX: Reached EOF after {} events for import_id: {}", event_count, self.import_id);
                    break;
                }
                Err(e) => return Err(NotearamaWebError::Client(crate::utilities::client::ClientError {
                    error: format!("XML parsing error: {}", e),
                    status: 400,
                })),
                _ => (),
            }
            buf.clear();
        }

        println!("ENEX: Completed streaming parse for import_id: {} - collected {} notes", 
                self.import_id, all_notes.len());
        
        // Process all notes as a single submission
        callback(all_notes, self.export_date, filename)?;
        
        Ok(())
    }

    async fn handle_start_element(&mut self, e: &BytesStart<'_>) -> Result<(), NotearamaWebError> {
        self.current_element = String::from_utf8_lossy(e.name().as_ref()).to_string();
        self.current_attributes.clear();
        
        for attr in e.attributes() {
            if let Ok(attr) = attr {
                let key = String::from_utf8_lossy(attr.key.as_ref()).to_string();
                let value = String::from_utf8_lossy(&attr.value).to_string();
                self.current_attributes.insert(key, value);
            }
        }
        println!("ENEX: Found element: {} for import_id: {}", self.current_element, self.import_id);
        match self.current_element.as_str() {
            "en-export" => {
                // Start of ENEX file - capture export-date
                println!("ENEX: attributes: {:?}", self.current_attributes);
                
                // Loop through each attribute and print data type and value
                for (key, value) in &self.current_attributes {
                    println!("ENEX: Attribute - Key: '{}' (String), Value: '{}' (String)", key, value);
                }
                if let Some(export_date_str) = self.current_attributes.get("export-date") {
                    println!("ENEX: export-date-str: {}", export_date_str);
                    // Parse ISO 8601 format like "20250329T170802Z"
                    match my_parse_iso8601_to_timestamp(export_date_str) {
                        Ok(export_date) => {
                            self.export_date = Some(export_date);
                            println!("ENEX: Found export-date: {} for import_id: {}", export_date, self.import_id);
                        }
                        Err(e) => {
                            println!("ENEX: Call to my_parse_iso8601_to_timestamp failed for '{}' as ISO 8601: {:?}", export_date_str, e);
                        }
                    }
                } else {
                    println!("ENEX: export_date_str not gotten");
                }
            }
            "note" => {
                self.in_note = true;
                let guid = if let Some(guid_str) = self.current_attributes.get("guid") {
                    // Try to parse the GUID string as a UUID
                    match Uuid::parse_str(guid_str) {
                        Ok(uuid) => uuid,
                        Err(e) => {
                            println!("ENEX: Invalid GUID '{}' for import_id: {}, generating new UUID: {:?}", guid_str, self.import_id, e);
                            Uuid::new_v4()
                        }
                    }
                } else {
                    // No GUID attribute found, generate a new UUID
                    println!("ENEX: No GUID attribute found for note in import_id: {}, generating new UUID", self.import_id);
                    Uuid::new_v4()
                };
                println!("ENEX: Found note element with guid: {} for import_id: {}", guid, self.import_id);
                self.current_note = Some(StreamingEnexNote {
                    guid,
                    title: String::new(),
                    content: String::new(),
                    created: 0,
                    updated: 0,
                    resources: None,
                });
            }
            "notebook" => {
                // Notebook elements are ignored - we process all notes as a single submission
            }
            "resource" => {
                self.in_resource = true;
                self.current_resource = Some(EnexResource {
                    data: String::new(),
                    mime_type: String::new(),
                    width: None,
                    height: None,
                    duration: None,
                    file_name: None,
                    hash: None,
                });
            }
            "data" => {
                if self.in_resource {
                    self.in_content = true;
                    self.content_buffer.clear();
                }
            }
            "mime" => {
                if self.in_resource {
                    self.in_content = true;
                    self.content_buffer.clear();
                }
            }
            "resource-attributes" => {
                if self.in_resource {
                    self.in_resource_attributes = true;
                }
            }
            "width" => {
                if self.in_resource_attributes {
                    self.in_content = true;
                    self.content_buffer.clear();
                }
            }
            "height" => {
                if self.in_resource_attributes {
                    self.in_content = true;
                    self.content_buffer.clear();
                }
            }
            "duration" => {
                if self.in_resource_attributes {
                    self.in_content = true;
                    self.content_buffer.clear();
                }
            }
            "file-name" => {
                if self.in_resource_attributes {
                    self.in_content = true;
                    self.content_buffer.clear();
                }
            }
            "title" => {
                if self.in_note {
                    self.in_content = true;
                    self.content_buffer.clear();
                }
            }
            "created" => {
                if self.in_note {
                    self.in_content = true;
                    self.content_buffer.clear();
                }
            }
            "updated" => {
                if self.in_note {
                    self.in_content = true;
                    self.content_buffer.clear();
                }
            }
            "content" => {
                self.in_content = true;
                self.content_buffer.clear();
            }
            _ => {}
        }

        Ok(())
    }

    async fn handle_end_element(&mut self, e: &BytesEnd<'_>) -> Result<(), NotearamaWebError> {
        let element_name = String::from_utf8_lossy(e.name().as_ref()).to_string();

        match element_name.as_str() {
            "note" => {
                // Note will be collected in the main parsing loop
                self.in_note = false;
            }
            "notebook" => {
                // Notebook elements are ignored
            }
            "resource" => {
                if let Some(resource) = self.current_resource.take() {
                    if let Some(note) = &mut self.current_note {
                        if note.resources.is_none() {
                            note.resources = Some(HashMap::new());
                        }
                        if let Some(ref mut resources) = note.resources {
                            // Calculate MD5 hash of the decoded binary data
                            let cleaned_data = resource.data.trim().replace('\n', "").replace('\r', "");
                            if let Ok(decoded_data) = general_purpose::STANDARD.decode(&cleaned_data) {
                                let digest = compute(&decoded_data);
                                let md5_hash = format!("{:x}", digest);
                                println!("ENEX: Calculated MD5 hash for resource: {}", md5_hash);
                                resources.insert(md5_hash, resource);
                            } else {
                                println!("ENEX: Failed to decode base64 data for resource, skipping");
                            }
                        }
                    }
                }
                self.in_resource = false;
            }
            "content" => {
                println!("ENEX: Found end content element with content: {}", self.content_buffer);
                println!("ENEX: in_note: {}", self.in_note);
                if self.in_note {
                    println!("ENEX: processing content");
                    if let Some(note) = &mut self.current_note {
                        note.content = self.content_buffer.clone();
                        println!("ENEX: Captured content for note '{}': {} characters", note.title, note.content.len());
                    } else {
                        println!("ENEX: no note found");
                    }
                }
                println!("ENEX: self.current_note: {:?}", self.current_note);
                self.in_content = false;
            }
            "title" => {
                println!("ENEX: Found end title element with content: {}", self.content_buffer);
                println!("ENEX: in_note: {}", self.in_note);
                if self.in_note {
                    if let Some(note) = &mut self.current_note {
                        note.title = self.content_buffer.clone();
                    }
                }
                self.in_content = false;
            }
            "created" => {
                if self.in_note {
                    if let Some(note) = &mut self.current_note {
                        match my_parse_iso8601_to_timestamp(&self.content_buffer) {
                            Ok(timestamp) => {
                                note.created = timestamp;
                                println!("ENEX: Parsed created timestamp: {} for note: {}", timestamp, note.title);
                            }
                            Err(e) => {
                                println!("ENEX: Failed to parse created timestamp '{}': {:?}", self.content_buffer, e);
                            }
                        }
                    }
                }
                self.in_content = false;
            }
            "updated" => {
                if self.in_note {
                    if let Some(note) = &mut self.current_note {
                        match my_parse_iso8601_to_timestamp(&self.content_buffer) {
                            Ok(timestamp) => {
                                note.updated = timestamp;
                                println!("ENEX: Parsed updated timestamp: {} for note: {}", timestamp, note.title);
                            }
                            Err(e) => {
                                println!("ENEX: Failed to parse updated timestamp '{}': {:?}", self.content_buffer, e);
                            }
                        }
                    }
                }
                self.in_content = false;
            }
            "data" => {
                if self.in_resource {
                    if let Some(resource) = &mut self.current_resource {
                        resource.data = self.content_buffer.clone();
                    }
                } else if self.in_note {
                    if let Some(note) = &mut self.current_note {
                        note.content = self.content_buffer.clone();
                    }
                }
            }
            "mime" => {
                if self.in_resource {
                    if let Some(resource) = &mut self.current_resource {
                        resource.mime_type = self.content_buffer.clone();
                    }
                }
            }
            "file-name" => {
                if self.in_resource_attributes {
                    if let Some(resource) = &mut self.current_resource {
                        resource.file_name = Some(self.content_buffer.clone());
                    }
                }
            }
            "width" => {
                if self.in_resource_attributes {
                    if let Some(resource) = &mut self.current_resource {
                        resource.width = Some(self.content_buffer.parse::<i32>().unwrap());
                    }
                }
            }
            "height" => {
                if self.in_resource_attributes {
                    if let Some(resource) = &mut self.current_resource {
                        resource.height = Some(self.content_buffer.parse::<i32>().unwrap());
                    }
                }
            }
            "duration" => {
                if self.in_resource_attributes {
                    if let Some(resource) = &mut self.current_resource {
                        resource.duration = Some(self.content_buffer.parse::<i32>().unwrap());
                    }
                }
            }
            _ => {}
        }

        self.content_buffer.clear();
        Ok(())
    }

    async fn handle_text(&mut self, e: &BytesText<'_>) -> Result<(), NotearamaWebError> {
        if self.in_content {
            let text = e.unescape().map_err(|e| NotearamaWebError::Client(crate::utilities::client::ClientError {
                error: format!("Text unescape error: {}", e),
                status: 400,
            }))?;
            self.content_buffer.push_str(&text);
        }
        Ok(())
    }

    async fn handle_cdata(&mut self, e: &BytesCData<'_>) -> Result<(), NotearamaWebError> {
        if self.in_content {
            let cdata = String::from_utf8_lossy(&e).to_string();
            println!("ENEX: Found CDATA content: {} characters", cdata.len());
            self.content_buffer.push_str(&cdata);
        }
        Ok(())
    }

}

fn my_parse_iso8601_to_timestamp(date_str: &str) -> Result<u64, Box<dyn std::error::Error>> {
    println!("ENEX: My Parsing ISO 8601 date string: {}", date_str);
    // Handle compact ISO 8601 format like "20250329T170802Z"
    if date_str.len() == 16 && date_str.ends_with('Z') {
        // Parse compact format: YYYYMMDDTHHMMSSZ
        let year = date_str[0..4].parse::<i32>()?;
        let month = date_str[4..6].parse::<u32>()?;
        let day = date_str[6..8].parse::<u32>()?;
        let hour = date_str[9..11].parse::<u32>()?;
        let minute = date_str[11..13].parse::<u32>()?;
        let second = date_str[13..15].parse::<u32>()?;
        
        println!("ENEX: Parsed date components - Year: {}, Month: {}, Day: {}, Hour: {}, Minute: {}, Second: {}", 
                 year, month, day, hour, minute, second);
        
        // Create NaiveDateTime (UTC since Z suffix)
        let naive_dt = chrono::NaiveDateTime::new(
            chrono::NaiveDate::from_ymd_opt(year, month, day)
                .ok_or("Invalid date")?,
            chrono::NaiveTime::from_hms_opt(hour, minute, second)
                .ok_or("Invalid time")?
        );
        
        // Convert to UTC DateTime
        let utc_dt = chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(naive_dt, chrono::Utc);
        
        // Convert to Unix timestamp (milliseconds since epoch)
        Ok(utc_dt.timestamp_millis() as u64)
    } else {
        // Try to parse as standard ISO 8601 format
        let datetime = chrono::DateTime::parse_from_rfc3339(date_str)?;
        Ok(datetime.timestamp_millis() as u64)
    }
}

// Background processing job queue
#[derive(Clone)]
pub struct EnexProcessingJob {
    pub import_id: Uuid,
    pub user_id: Uuid,
    pub file_path: String,
    pub filename: String,
    pub file_size: u64,
}

#[derive(Clone)]
pub struct EnexJobQueue {
    sender: mpsc::UnboundedSender<EnexProcessingJob>,
    metrics: Option<Arc<Metrics>>,
}

impl EnexJobQueue {
    pub fn new() -> (Self, mpsc::UnboundedReceiver<EnexProcessingJob>) {
        let (sender, receiver) = mpsc::unbounded_channel();
        (Self { sender, metrics: None }, receiver)
    }

    pub fn with_metrics(mut self, metrics: Arc<Metrics>) -> Self {
        self.metrics = Some(metrics);
        self
    }

    pub async fn enqueue(&self, job: EnexProcessingJob) -> Result<(), NotearamaWebError> {
        println!("ENEX: Enqueuing job for import_id: {}", job.import_id);
        
        // Update metrics
        if let Some(metrics) = &self.metrics {
            metrics.update_enex_jobs_queued();
        }
        
        self.sender.send(job).map_err(|_| NotearamaWebError::Client(crate::utilities::client::ClientError {
            error: "Failed to enqueue processing job".to_string(),
            status: 500,
        }))?;
        Ok(())
    }
}

// Background worker
pub struct EnexWorker {
    receiver: mpsc::UnboundedReceiver<EnexProcessingJob>,
    progress_sender: mpsc::UnboundedSender<ProcessingProgress>,
    metrics: Option<Arc<Metrics>>,
}

impl EnexWorker {
    pub fn new(receiver: mpsc::UnboundedReceiver<EnexProcessingJob>) -> (Self, mpsc::UnboundedReceiver<ProcessingProgress>) {
        let (progress_sender, progress_receiver) = mpsc::unbounded_channel();
        (Self { receiver, progress_sender, metrics: None }, progress_receiver)
    }

    pub fn with_metrics(mut self, metrics: Arc<Metrics>) -> Self {
        self.metrics = Some(metrics);
        self
    }

    pub async fn start_worker(mut self, state: Arc<crate::state::AppState>) {
        println!("ENEX: Background worker started successfully");
        
        // Mark worker as active
        if let Some(metrics) = &self.metrics {
            metrics.set_enex_worker_active(true);
        }
        
        while let Some(job) = self.receiver.recv().await {
            println!("ENEX: Worker received job for import_id: {}", job.import_id);
            let progress_sender = self.progress_sender.clone();
            let state_clone = state.clone();
            
            // Spawn processing task
            let progress_sender_clone = progress_sender.clone();
            task::spawn(async move {
                if let Err(e) = Self::process_job(job.clone(), state_clone.clone(), progress_sender).await {
                    eprintln!("ENEX processing error for import_id {}: {:?}", job.import_id, e);
                    
                    // Update metrics - job failed
                    state_clone.metrics.update_enex_jobs_failed();
                    
                    // Send failure progress update
                    let failure_progress = ProcessingProgress {
                        import_id: job.import_id,
                        status: ProcessingStatus::Failed(format!("Processing failed: {}", e)),
                        notebooks_processed: 0,
                        notes_processed: 0,
                        total_notebooks: None,
                        total_notes: None,
                        current_notebook: None,
                        error_message: Some(format!("Processing failed: {}", e)),
                        started_at: Utc::now().naive_utc(),
                        updated_at: Utc::now().naive_utc(),
                    };
                    let _ = progress_sender_clone.send(failure_progress);
                }
            });
        }
    }

    async fn process_job(
        job: EnexProcessingJob,
        state: Arc<crate::state::AppState>,
        progress_sender: mpsc::UnboundedSender<ProcessingProgress>,
    ) -> Result<(), NotearamaWebError> {
        // Update status to parsing
        let progress = ProcessingProgress {
            import_id: job.import_id,
            status: ProcessingStatus::Parsing,
            notebooks_processed: 0,
            notes_processed: 0,
            total_notebooks: None,
            total_notes: None,
            current_notebook: None,
            error_message: None,
            started_at: Utc::now().naive_utc(),
            updated_at: Utc::now().naive_utc(),
        };
        let _ = progress_sender.send(progress);

        // Read file content
        let file_content = tokio::fs::read(&job.file_path).await?;
        
        // Create streaming parser
        let parser = StreamingEnexParser::new(file_content)
            .with_progress_sender(progress_sender.clone())
            .with_import_id(job.import_id);

        // Store values we need after the closure
        let _job_id = job.import_id;
        let file_path = job.file_path.clone();
        let progress_sender_final = progress_sender.clone();
        let state_for_metrics = state.clone();
        let job_for_logging = job.clone();

        // Process all notes as a single submission
        parser.parse_streaming(move |all_notes, export_date, _filename| {
            let state = state.clone();
            let job = job.clone();
            let progress_sender = progress_sender_final.clone();
            
            // Process all notes as a single submission
            tokio::spawn(async move {
                if let Err(e) = Self::process_enex_file(all_notes, export_date, &job, &state, &progress_sender).await {
                    eprintln!("ENEX processing error for import_id {}: {:?}", 
                             job.import_id, e);
                }
            });
            
            Ok(()) // Return Ok since we're spawning the task
        }).await?;

        // Mark as completed - we'll get the actual counts from the callback
        // The final progress will be sent from the process_enex_file function

        // Clean up temporary file
        let _ = tokio::fs::remove_file(&file_path).await;

        // Update metrics - job completed successfully
        state_for_metrics.metrics.update_enex_jobs_processed();
        println!("ENEX: Successfully processed job for import_id: {}", job_for_logging.import_id);

        Ok(())
    }

    async fn process_enex_file(
        all_notes: Vec<StreamingEnexNote>,
        export_date: Option<u64>,
        job: &EnexProcessingJob,
        state: &Arc<crate::state::AppState>,
        progress_sender: &mpsc::UnboundedSender<ProcessingProgress>,
    ) -> Result<(), NotearamaWebError> {
        // Create single submission for entire ENEX file
        let submission_id = Uuid::new_v4();
        
        // Use filename as submission title
        let submission_title = job.filename.split('.').next().unwrap_or(&job.filename).to_string();
        
        let created_at = if let Some(export_date) = export_date {
            crate::utilities::conversion::millis_to_timestamp(export_date)?
        } else {
            Utc::now().naive_utc() // Fallback to current time
        };
        
        let submission = crate::db::model::Submission {
            id: submission_id,
            user_id: job.user_id,
            title: submission_title,
            total_notes: all_notes.len() as i32, // Count of all notes in the ENEX file
            created_at,
            updated_at: Utc::now().naive_utc(), // Current upload time
        };

        crate::db::query::create_submission(&state.pg_pool, &submission).await?;

        // Process each note
        for enex_note in &all_notes {
            Self::process_note(state, &submission_id, enex_note).await?;
        }

        // Send final completion progress update
        let final_progress = ProcessingProgress {
            import_id: job.import_id,
            status: ProcessingStatus::Completed,
            notebooks_processed: 1, // Single submission per ENEX file
            notes_processed: all_notes.len() as u32,
            total_notebooks: Some(1), // Single submission per ENEX file
            total_notes: Some(all_notes.len() as u32),
            current_notebook: Some("Completed".to_string()),
            error_message: None,
            started_at: Utc::now().naive_utc(),
            updated_at: Utc::now().naive_utc(),
        };
        let _ = progress_sender.send(final_progress);

        Ok(())
    }

    async fn process_note(
        state: &Arc<crate::state::AppState>,
        submission_id: &Uuid,
        enex_note: &StreamingEnexNote,
    ) -> Result<(), NotearamaWebError> {
        // Convert ENEX note to EvernoteToProcess format
        let note_id = Uuid::new_v4();
        println!("ENEX: enex_note.content: {}", enex_note.content);
        
        // Create EvernoteToProcess directly from ENEX note
        let note_to_process = Self::create_evernote_to_process(enex_note)?;
        println!("ENEX: note_to_process.content: {}", note_to_process.content);
        // Clean the content before creating the document
        let cleaned_content = note_to_process.content
            .trim()  // Remove leading/trailing whitespace
            .replace("\\n", "")  // Remove escaped newlines
            .replace("\\r", "")  // Remove escaped carriage returns
            .replace("\\t", "")  // Remove escaped tabs
            .replace("\\\"", "\"")  // Unescape quotes
            .replace("\\\\", "\\")  // Unescape backslashes
            .replace("\\", "");  // Remove any remaining escape characters
        
        // Use existing Evernote processing logic
        let mut document_to_process = crate::utilities::evernote::NotearamaNoteDocument::new(&cleaned_content);
        println!("ENEX: initial document_to_process: {:?}", document_to_process);
        document_to_process.remove_tags();
        document_to_process.transform_todos();
        document_to_process.process_codeblocks();
        println!("ENEX: document_to_process: before process attachments {:?}", document_to_process);
        println!("ENEX: Number of resources: {:?}", note_to_process.resources.as_ref().map(|r| r.len()).unwrap_or(0));
        if let Some(resources) = &note_to_process.resources {
            let mime_types: Vec<&str> = resources.values()
                .map(|r| r.mime.as_str())
                .collect();
            println!("ENEX: Resource mime types: {:?}", mime_types);
        }
        // Process resources if any
        if let Some(resources) = &note_to_process.resources {
            document_to_process.process_attachments_and_media(resources, &state.antivirus, &state.aws_s3).await?;
        }
        //println!("ENEX: after process attachments document_to_process: {:?}", document_to_process);
        document_to_process.process_data_url_elements(&state.aws_s3).await?;
        document_to_process.process_evernote_internal_links();
        //println!("ENEX: after process evernote internal document_to_process: {:?}", document_to_process);
        // Extract en-note content from the CDATA
        println!("ENEX: Extracting en-note content from the CDATA");
        println!("ENEX: enex_note.content: {}", enex_note.content);
        let en_note_content = Self::extract_en_note_content(&enex_note.content);
        println!("ENEX: en_note_content: {}", en_note_content);
        // Generate snippet from first 20 characters of the processed content
        let snippet = Self::generate_snippet_from_content(&en_note_content);
        println!("ENEX: snippet: {}", snippet);
        // Create submitted note record
        let submitted_note = crate::utilities::evernote::SubmittedNote {
            id: note_id,
            title: enex_note.title.clone(),
            content: crate::utilities::evernote::element_to_string(&document_to_process.root), // Use the processed document content
            snippet,
            created: enex_note.created as i64,
            updated: enex_note.updated as i64,
            notebook_guid: *submission_id,
            css_file_url: None,
            css_file_hash: None,
            note_url: String::new(), // Set to empty string (null equivalent)
        };
        println!("ENEX: submitted_note: {:?}", submitted_note);
        crate::db::query::create_submitted_note(&state.pg_pool, &submitted_note, submission_id).await?;

        Ok(())
    }

    fn create_evernote_to_process(enex_note: &StreamingEnexNote) -> Result<crate::utilities::evernote::EvernoteToProcess, NotearamaWebError> {
        use std::collections::HashMap;
        
        // Convert ENEX resources to NotearamaNoteResource HashMap
        let mut resources_collector: HashMap<String, crate::utilities::evernote::NotearamaNoteResource> = HashMap::new();
        
        if let Some(enex_resources) = &enex_note.resources {
            for (content_hash_key, enex_resource) in enex_resources {
                // Decode base64 data (trim whitespace and newlines first)
                let cleaned_data = enex_resource.data.trim().replace('\n', "").replace('\r', "");
                let decoded_data = general_purpose::STANDARD.decode(&cleaned_data)
                    .map_err(|e| NotearamaWebError::Client(crate::utilities::client::ClientError {
                        error: format!("Failed to decode base64 data: {} (cleaned data: {}...)", e, &cleaned_data[..std::cmp::min(50, cleaned_data.len())]),
                        status: 400,
                    }))?;
                
                // Create NotearamaNoteResourceBodyHash with content_hash from en-media hash attribute
                // and file_name from resource-attributes/file-name
                let body_hash = crate::utilities::evernote::NotearamaNoteResourceBodyHash {
                    content_hash: enex_resource.hash.clone().unwrap_or_default(),
                    file_name: enex_resource.file_name.clone().unwrap_or_default(),
                };
                
                // Create NotearamaNoteResourceData with proper structure
                let resource_data = crate::utilities::evernote::NotearamaNoteResourceData {
                    body_hash,
                    size: decoded_data.len() as i32,
                    body: decoded_data,
                };
                
                // Create NotearamaNoteResource
                let notearama_resource = crate::utilities::evernote::NotearamaNoteResource {
                    data: resource_data,
                    mime: enex_resource.mime_type.clone(),
                    width: enex_resource.width.map(|w| w as i16),
                    height: enex_resource.height.map(|h| h as i16),
                    duration: enex_resource.duration.map(|d| d as i16),
                    original_file_name: enex_resource.file_name.clone().unwrap_or_default(),
                };
                
                // Use MD5 hash as the key (same as the ENEX resources HashMap key)
                resources_collector.insert(
                    content_hash_key.clone(),
                    notearama_resource
                );
            }
        }

        // Create EvernoteToProcess directly
        let note_to_process = crate::utilities::evernote::EvernoteToProcess {
            guid: enex_note.guid,
            title: enex_note.title.clone(),
            content: enex_note.content.clone(),
            created: enex_note.created as i64,
            updated: enex_note.updated as i64,
            notebook_guid: enex_note.guid, // Use note GUID as notebook GUID for ENEX
            resources: if resources_collector.is_empty() { None } else { Some(resources_collector) },
        };

        Ok(note_to_process)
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


    fn extract_en_note_content(cdata_content: &str) -> String {
        // Parse the CDATA content to extract the en-note element using streaming parser
        println!("ENEX: Extracting en-note content from the CDATA");
        println!("ENEX: cdata_content: {}", cdata_content);
        
        let mut extracted_content = String::new();
        let mut in_en_note = false;
        let mut _depth = 0;
        
        // Clean the content - remove DOCTYPE and other non-XML elements that cause parsing issues
        let cleaned_content = cdata_content.trim();
        let mut xml_content = cleaned_content;
        
        // If the content starts with DOCTYPE, find the first <en-note> element
        if cleaned_content.starts_with("<!DOCTYPE") {
            if let Some(start_pos) = cleaned_content.find("<en-note") {
                xml_content = &cleaned_content[start_pos..];
            }
        }
        
        // Use a simple approach: find the en-note element and extract its content
        let mut reader = Reader::from_str(xml_content);
        
        let mut buf = Vec::new();
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(ref e)) => {
                    let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                    if name == "en-note" {
                        in_en_note = true;
                        _depth = 1;
                        // Start capturing the en-note element
                        extracted_content.push_str(&format!("<{}", name));
                        for attr in e.attributes() {
                            if let Ok(attr) = attr {
                                let key = String::from_utf8_lossy(attr.key.as_ref());
                                let value = String::from_utf8_lossy(&attr.value);
                                extracted_content.push_str(&format!(" {}=\"{}\"", key, value));
                            }
                        }
                        extracted_content.push('>');
                    } else if in_en_note {
                        _depth += 1;
                        extracted_content.push_str(&format!("<{}", name));
                        
                        // Special handling for en-media elements to extract type and hash attributes
                        if name == "en-media" {
                            let mut media_type = String::new();
                            let mut media_hash = String::new();
                            
                            for attr in e.attributes() {
                                if let Ok(attr) = attr {
                                    let key = String::from_utf8_lossy(attr.key.as_ref());
                                    let value = String::from_utf8_lossy(&attr.value);
                                    
                                    if key == "type" {
                                        media_type = value.to_string();
                                    } else if key == "hash" {
                                        media_hash = value.to_string();
                                    }
                                    
                                    extracted_content.push_str(&format!(" {}=\"{}\"", key, value));
                                }
                            }
                            
                            // Log the extracted en-media attributes for debugging
                            if !media_type.is_empty() || !media_hash.is_empty() {
                                println!("ENEX: Found en-media element - type: '{}', hash: '{}'", media_type, media_hash);
                            }
                        } else {
                            // Regular element - just copy all attributes
                            for attr in e.attributes() {
                                if let Ok(attr) = attr {
                                    let key = String::from_utf8_lossy(attr.key.as_ref());
                                    let value = String::from_utf8_lossy(&attr.value);
                                    extracted_content.push_str(&format!(" {}=\"{}\"", key, value));
                                }
                            }
                        }
                        extracted_content.push('>');
                    }
                }
                Ok(Event::End(ref e)) => {
                    if in_en_note {
                        let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                        if name == "en-note" {
                            extracted_content.push_str(&format!("</{}>", name));
                            break; // We've captured the complete en-note element
                        } else {
                            _depth -= 1;
                            extracted_content.push_str(&format!("</{}>", name));
                        }
                    }
                }
                Ok(Event::Text(ref e)) => {
                    if in_en_note {
                        let text = e.unescape().unwrap_or_default();
                        extracted_content.push_str(&text);
                    }
                }
                Ok(Event::CData(ref e)) => {
                    if in_en_note {
                        let cdata = String::from_utf8_lossy(&e);
                        extracted_content.push_str(&format!("<![CDATA[{}]]>", cdata));
                    }
                }
                Ok(Event::Eof) => break,
                Err(e) => {
                    println!("ENEX: Streaming parse error: {:?}", e);
                    return cdata_content.to_string();
                }
                _ => {}
            }
            buf.clear();
        }
        
        if extracted_content.is_empty() {
            println!("ENEX: No en-note element found, returning original content");
            cdata_content.to_string()
        } else {
            println!("ENEX: Extracted en-note content: {}", extracted_content);
            extracted_content
        }
    }

    fn generate_snippet_from_content(content: &str) -> String {
        // Extract first 20 characters from content
        let text_content = html2text::from_read(content.as_bytes(), 20);
        let snippet = text_content.lines().next().unwrap_or("").to_string();
        if snippet.len() > 20 {
            format!("{}...", &snippet[..17])
        } else {
            snippet
        }
    }


    fn extract_text_from_element(element: &xmltree::Element) -> String {
        let mut text = String::new();
        for child in &element.children {
            match child {
                xmltree::XMLNode::Text(t) => text.push_str(t),
                xmltree::XMLNode::Element(e) => text.push_str(&Self::extract_text_from_element(e)),
                _ => {}
            }
        }
        text.trim().to_string()
    }
}
