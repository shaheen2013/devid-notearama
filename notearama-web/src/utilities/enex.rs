use xmltree::{Element as XmlElement, XMLNode};
use std::io::Cursor;
use uuid::Uuid;
use crate::db::model::{EnexNotebook, EnexNote, EnexResource};
use crate::error::NotearamaWebError;

pub struct EnexParser {
    content: String,
}

impl EnexParser {
    pub fn new(content: String) -> Self {
        Self { content }
    }

    pub fn parse(&self) -> Result<Vec<EnexNotebook>, EnexParseError> {
        let root = XmlElement::parse(&mut Cursor::new(&self.content))
            .map_err(|e| EnexParseError::XmlParseError(e.to_string()))?;

        // Validate this is an ENEX file
        if root.name != "en-export" {
            return Err(EnexParseError::InvalidFormat("Not a valid ENEX file".to_string()));
        }

        let mut notebooks = Vec::new();
        
        // Parse notebooks - ENEX files typically contain one notebook with multiple notes
        let mut notebook_notes = Vec::new();
        let mut notebook_name = String::new();
        let mut notebook_created = 0u64;
        let mut notebook_updated = 0u64;

        for note_elem in root.children.iter() {
            if let XMLNode::Element(note) = note_elem {
                if note.name == "note" {
                    let parsed_note = self.parse_note(note)?;
                    
                    // Use the first note's title as the notebook name if not set
                    if notebook_name.is_empty() {
                        notebook_name = parsed_note.title.clone();
                    }
                    
                    // Use the earliest created date and latest updated date
                    if notebook_created == 0 || parsed_note.created < notebook_created {
                        notebook_created = parsed_note.created;
                    }
                    if parsed_note.updated > notebook_updated {
                        notebook_updated = parsed_note.updated;
                    }
                    
                    notebook_notes.push(parsed_note);
                }
            }
        }

        if !notebook_notes.is_empty() {
            let notebook = EnexNotebook {
                guid: Uuid::new_v4().to_string(),
                name: notebook_name,
                created: notebook_created,
                updated: notebook_updated,
                notes: notebook_notes,
            };
            notebooks.push(notebook);
        }

        Ok(notebooks)
    }

    fn parse_note(&self, note_elem: &XmlElement) -> Result<EnexNote, EnexParseError> {
        let mut title = String::new();
        let mut content = String::new();
        let mut created = 0u64;
        let mut updated = 0u64;
        let mut resources = Vec::new();

        for child in &note_elem.children {
            if let XMLNode::Element(elem) = child {
                match elem.name.as_str() {
                    "title" => {
                        title = self.get_text_content(elem);
                    }
                    "content" => {
                        content = self.get_text_content(elem);
                    }
                    "created" => {
                        created = self.get_text_content(elem).parse().unwrap_or(0);
                    }
                    "updated" => {
                        updated = self.get_text_content(elem).parse().unwrap_or(0);
                    }
                    "resource" => {
                        let resource = self.parse_resource(elem)?;
                        resources.push(resource);
                    }
                    _ => {}
                }
            }
        }

        let note = EnexNote {
            guid: Uuid::new_v4().to_string(),
            title: if title.is_empty() { "Untitled Note".to_string() } else { title },
            content: if content.is_empty() { "<div></div>".to_string() } else { content },
            created: if created == 0 { chrono::Utc::now().timestamp_millis() as u64 } else { created },
            updated: if updated == 0 { chrono::Utc::now().timestamp_millis() as u64 } else { updated },
            resources: if resources.is_empty() { None } else { Some(resources) },
        };

        Ok(note)
    }

    fn parse_resource(&self, resource_elem: &XmlElement) -> Result<EnexResource, EnexParseError> {
        let mut data = String::new();
        let mut mime_type = String::new();
        let mut width = None;
        let mut height = None;
        let mut duration = None;
        let mut file_name = None;

        for child in &resource_elem.children {
            if let XMLNode::Element(elem) = child {
                match elem.name.as_str() {
                    "data" => {
                        data = self.get_text_content(elem);
                    }
                    "mime" => {
                        mime_type = self.get_text_content(elem);
                    }
                    "width" => {
                        width = self.get_text_content(elem).parse().ok();
                    }
                    "height" => {
                        height = self.get_text_content(elem).parse().ok();
                    }
                    "duration" => {
                        duration = self.get_text_content(elem).parse().ok();
                    }
                    "recognition" => {
                        // Parse recognition data for file names
                        if let Some(recognition_data) = elem.get_child("objID") {
                            // Extract filename from recognition data if available
                            if let Some(filename_text) = recognition_data.get_text() {
                                file_name = Some(filename_text.clone());
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        Ok(EnexResource {
            data,
            mime_type: if mime_type.is_empty() { "application/octet-stream".to_string() } else { mime_type },
            width,
            height,
            duration,
            file_name: file_name.map(|f| f.to_string()),
            hash: None,
        })
    }

    fn get_text_content(&self, elem: &XmlElement) -> String {
        elem.children.iter()
            .filter_map(|child| {
                if let XMLNode::Text(text) = child {
                    Some(text.clone())
                } else {
                    None
                }
            })
            .collect()
    }
}

#[derive(Debug)]
pub enum EnexParseError {
    XmlParseError(String),
    InvalidFormat(String),
    MissingField(String),
    InvalidData(String),
}

impl std::fmt::Display for EnexParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EnexParseError::XmlParseError(msg) => write!(f, "XML Parse Error: {}", msg),
            EnexParseError::InvalidFormat(msg) => write!(f, "Invalid Format: {}", msg),
            EnexParseError::MissingField(msg) => write!(f, "Missing Field: {}", msg),
            EnexParseError::InvalidData(msg) => write!(f, "Invalid Data: {}", msg),
        }
    }
}

impl std::error::Error for EnexParseError {}

impl From<EnexParseError> for NotearamaWebError {
    fn from(err: EnexParseError) -> Self {
        NotearamaWebError::Client(crate::utilities::client::ClientError {
            error: err.to_string(),
            status: 400,
        })
    }
}
