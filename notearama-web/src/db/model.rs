// IMPORTS
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;
use uuid::Uuid;

use crate::error::NotearamaWebError;


// STRUCT /////////////////////////////////////////////////////////////////////////////////////////


#[derive(Debug, Deserialize, Serialize)]
pub struct NotebookWithNotes {
  pub notebook: NotearamaNotebook,
  pub notes: Vec<NotearamaNote>,
}


///////////////////////////////////////////////////////////////////////////////////////////////////



// USER ///////////////////////////////////////////////////////////////////////


#[derive(Clone, Debug, Deserialize, Serialize, FromRow)]
pub struct User {
  pub id: Option<Uuid>,
  pub email: Option<String>,
  pub email_verified: Option<bool>,
  pub password: Option<String>,
  pub username: Option<String>,
  pub role_id: Option<i32>,
  pub sitemap: Option<String>,
  pub first_name: Option<String>,
  pub last_name: Option<String>,
  pub city: Option<String>,
  pub state: Option<String>,
  pub country: Option<String>,
  pub phone: Option<String>,
  pub mobile: Option<String>,
  pub created_at: Option<NaiveDateTime>,
  #[allow(dead_code)]
  pub updated_at: Option<NaiveDateTime>,
}


impl User {
  pub fn get_display_name(&self) -> String {
    match &self.first_name {
      ref name if **name == Some("New".to_string()) => "New-user".to_string(),
      name => name.clone().unwrap(),
    }
  }

  pub fn capitalize_first_char(&self) -> Option<char> {
    // Extract the first character, capitalize it, and return it
    match &self.first_name {
      Some(fname) => fname.chars().next().map(|first_char| first_char.to_uppercase().next().unwrap()),
      None => None,
    }
  }

  pub fn validate_username(&self) -> bool {
    let mut is_valid_name: bool = true;

    let first = match &self.first_name {
      Some(fname) => fname as &str,
      None => "User",
    };

    let last = match &self.last_name {
      Some(lname) => lname as &str,
      None => "User",
    };

    if first == "New" && last == "User" {
      is_valid_name = false;
    }

    if first == "" || last == "" {
      is_valid_name = false;
    }

    is_valid_name
  }

  pub fn get_id_owned(&self) -> Uuid {
    match &self.id {
      Some(id) => id.clone(),
      None => Uuid::nil()
    }
  }

  pub fn get_password_ref(&self) -> &str {
    match &self.password {
      Some(pass) => pass,
      None => "",
    }
  }

  pub fn email_is_verified(&self) -> bool {
    match self.email_verified {
      Some(is) => is,
      None => false,
    }
  }

  pub fn get_email_owned(&self) -> String {
    match &self.email {
      Some(email) => email.clone(),
      None => "".to_string()
    }
  }

  pub fn get_email_ref(&self) -> &str {
    match &self.email {
      Some(email) => email,
      None => "",
    }
  }

  pub fn get_first_name_owned(&self) -> String {
    match &self.first_name {
      Some(fname) => fname.clone(),
      None => "".to_string()
    }
  }

  pub fn get_role_string(&self) -> String {
    match &self.role_id {
      Some(2) => "Publisher".to_string(),
      Some(3) => "Self-Publisher".to_string(),
      _ => "User".to_string(),
    }
  }

  pub fn get_first_name_ref(&self) -> &str {
    match &self.first_name {
      Some(fname) => fname,
      None => "",
    }
  }

  pub fn get_last_name(&self) -> String {
    match &self.last_name {
      Some(opt) => opt.clone(),
      None => "".to_string()
    }
  }

  pub fn get_last_name_ref(&self) -> &str {
    match &self.last_name {
      Some(lname) => lname,
      None => "",
    }
  }

  pub fn get_city(&self) -> String {
    match &self.city {
      Some(opt) => opt.clone(),
      None => "".to_string()
    }
  }

  pub fn get_state(&self) -> String {
    match &self.state {
      Some(opt) => opt.clone(),
      None => "".to_string()
    }
  }

  pub fn get_country(&self) -> String {
    match &self.country {
      Some(opt) => opt.clone(),
      None => "".to_string()
    }
  }

  pub fn get_phone(&self) -> String {
    match &self.phone {
      Some(opt) => opt.clone(),
      None => "".to_string()
    }
  }

  pub fn get_mobile(&self) -> String {
    match &self.mobile {
      Some(opt) => opt.clone(),
      None => "".to_string()
    }
  }

  pub fn get_created_at(&self) -> String {
    match self.created_at {
      Some(ca) => ca.format("%d-%m-%Y").to_string(),
      None => "".to_string(),
    }
  }

  pub fn is_publisher(&self) -> bool {
    match self.role_id {
      Some(id) => {
        id > 1
      },
      None => false,
    }
  }
}

pub struct NewUser {
  pub id: Uuid,
  pub email: String,
  pub email_verified: bool,
  pub password: String,
  pub username: String,
  #[allow(dead_code)]
  pub role_id: i32,
  pub first_name: String,
  pub last_name: Option<String>,
}



#[derive(Debug, Deserialize, Serialize)]
pub struct SubmissionQueryResponse {
  pub id: Option<Uuid>,
  pub user_id: Option<Uuid>,
  pub title: Option<String>,
  pub total_notes: Option<i32>,
  pub created_at: Option<NaiveDateTime>,
  pub updated_at: Option<NaiveDateTime>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SubmissionQueryResponses {
  pub submissions: Vec<SubmissionQueryResponse>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Submission {
  pub id: Uuid,
  pub user_id: Uuid,
  pub title: String,
  pub total_notes: i32,
  pub created_at: NaiveDateTime,
  pub updated_at: NaiveDateTime,
}


#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct NotebookJoinNoteRow {
  pub notebook_id: Option<Uuid>,
  pub user_id: Option<Uuid>,
  pub category_id: Option<i32>,
  pub featured: Option<bool>,
  pub notebook_views: Option<i64>,
  pub notebook_rating: Option<f64>,
  pub notebook_title: Option<String>,
  pub notebook_url: Option<String>,
  pub total_notes: Option<i32>,
  pub platform_created_at_notebook: Option<NaiveDateTime>,
  pub platform_updated_at_notebook: Option<NaiveDateTime>,
  pub created_at_notebook: Option<NaiveDateTime>,
  pub updated_at_notebook: Option<NaiveDateTime>,


  pub note_id: Option<Uuid>,
  pub note_notebook_id: Option<Uuid>,
  pub note_views: Option<i64>,
  pub note_rating: Option<f64>,
  pub note_title: Option<String>,
  pub content: Option<String>,
  pub snippet: Option<String>,
  pub css_file_url: Option<String>,
  pub css_file_hash: Option<String>,
  pub note_url: Option<String>,
  pub platform_created_at_note: Option<NaiveDateTime>,
  pub platform_updated_at_note: Option<NaiveDateTime>,
  pub created_at: Option<NaiveDateTime>,
  pub updated_at: Option<NaiveDateTime>,
}


impl SubmissionQueryResponses {
  pub fn generate_guid_map(&self) -> HashMap<String, bool> {
    let mut submission_guids: HashMap<String, bool> = HashMap::new();

    for submission in &self.submissions {
      if let Some(guid) = &submission.id {
        submission_guids.insert(guid.to_string(), true);
      }
    }
    submission_guids
  }

  pub fn to_submissions(&self) -> Option<Vec<Submission>> {
    let mut submissions: Vec<Submission> = Vec::new();

    let mut id: Uuid;
    let mut user_id: Uuid;
    let mut title: String;
    let mut total_notes: i32;
    let mut created_at: NaiveDateTime;
    let mut updated_at: NaiveDateTime;

    for sub in &self.submissions {
      if let Some(guid) = sub.id {
        id = guid.clone();
      } else {
        return None;
      }
      if let Some(guid) = sub.user_id {
        user_id = guid.clone();
      } else {
        return None;
      }
      if let Some(t) = &sub.title {
        title = t.clone();
      } else {
        return None;
      }
      if let Some(total) = sub.total_notes {
        total_notes = total;
      } else {
        return None;
      }
      if let Some(ca) = sub.created_at {
        created_at = ca.clone();
      } else {
        return None;
      }
      if let Some(ua) = sub.updated_at {
        updated_at = ua.clone();
      } else {
        return None;
      }

      submissions.push(
        Submission {
          id,
          user_id,
          title,
          total_notes,
          created_at,
          updated_at,
        }
      );
    }

    Some(submissions)
  }
}








#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct NotearamaNotebook {
  pub id: Option<Uuid>,
  pub user_id: Option<Uuid>,
  pub category: Option<i32>,
  pub featured: Option<bool>,
  pub title: Option<String>,
  pub notebook_url: Option<String>,
  pub total_notes: Option<i32>,
  pub views: Option<i64>,
  pub rating: Option<f64>,
  pub platform_created_at: Option<NaiveDateTime>,
  pub platform_updated_at: Option<NaiveDateTime>,
  pub created_at: Option<NaiveDateTime>,
  pub updated_at: Option<NaiveDateTime>,
}


#[derive(Clone, Debug, Deserialize, Serialize, FromRow)]
pub struct NotearamaNote {
  pub id: Option<Uuid>,
  pub notebook_id: Option<Uuid>,
  pub views: Option<i64>,
  pub rating: Option<f64>,
  pub title: Option<String>,
  pub content: Option<String>,
  pub snippet: Option<String>,
  pub css_file_url: Option<String>,
  pub css_file_hash: Option<String>,
  pub note_url: Option<String>,
  pub platform_created_at: Option<NaiveDateTime>,
  pub platform_updated_at: Option<NaiveDateTime>,
  pub created_at: Option<NaiveDateTime>,
  pub updated_at: Option<NaiveDateTime>,
}


#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct Category {
  pub id: Option<i32>,
  pub category: Option<String>,
}


#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct Sitemap {
  pub user_id: Option<Uuid>,
  pub sitemap: Option<String>,
  pub last_updated: Option<NaiveDateTime>,
}


impl NotearamaNotebook {
  pub fn get_category_str_owned(&self) -> String {
    match &self.category {
      Some(1) => "Animals".to_string(),
      Some(2) => "Architecture".to_string(),
      Some(3) => "Art & Design".to_string(),
      Some(4) => "Automotive".to_string(),
      Some(5) => "Business".to_string(),
      Some(6) => "Education".to_string(),
      Some(7) => "Entertainment".to_string(),
      Some(8) => "Fashion".to_string(),
      Some(9) => "Finance".to_string(),
      Some(10) => "Fitness".to_string(),
      Some(11) => "Food & Drink".to_string(),
      Some(12) => "History".to_string(),
      Some(13) => "Health & Beauty".to_string(),
      Some(14) => "Home & Garden".to_string(),
      Some(15) => "How-To/DIY".to_string(),
      Some(16) => "Lifestyle".to_string(),
      Some(17) => "Literature".to_string(),
      Some(18) => "Music".to_string(),
      Some(19) => "Nature".to_string(),
      Some(20) => "Politics".to_string(),
      Some(21) => "Religion & Spirituality".to_string(),
      Some(22) => "Science".to_string(),
      Some(23) => "Sports".to_string(),
      Some(24) => "Technology".to_string(),
      Some(25) => "Travel".to_string(),
      _=> "".to_string(),
    }
  }

  pub fn get_category_str_ref(&self) -> &str {
    match &self.category {
      Some(1) => "Animals",
      Some(2) => "Architecture",
      Some(3) => "Art & Design",
      Some(4) => "Automotive",
      Some(5) => "Business",
      Some(6) => "Education",
      Some(7) => "Entertainment",
      Some(8) => "Fashion",
      Some(9) => "Finance",
      Some(10) => "Fitness",
      Some(11) => "Food & Drink",
      Some(12) => "History",
      Some(13) => "Health & Beauty",
      Some(14) => "Home & Garden",
      Some(15) => "How-To/DIY",
      Some(16) => "Lifestyle",
      Some(17) => "Literature",
      Some(18) => "Music",
      Some(19) => "Nature",
      Some(20) => "Politics",
      Some(21) => "Religion & Spirituality",
      Some(22) => "Science",
      Some(23) => "Sports",
      Some(24) => "Technology",
      Some(25) => "Travel",
      _=> "",
    }
  }

  pub fn get_id_as_string(&self) -> Result<String, NotearamaWebError> {
    match &self.id {
      Some(id) => Ok(id.to_string()),
      None => return Err(NotearamaWebError::ActixServer("Notebook does not have a valid uuid.".to_string()))
    }
  }
}


// #[derive(Debug, Deserialize, Serialize, FromRow)]
// pub struct Submission {
//   pub id: Option<Uuid>,
//   pub user_id: Option<Uuid>,
//   pub title: Option<String>,
//   pub total_notes: Option<i32>,
//   pub created_at: Option<NaiveDateTime>,
//   pub updated_at: Option<NaiveDateTime>,
//   pub submitted_at: Option<NaiveDateTime>,
// }

// #[derive(Debug, Deserialize, Serialize, FromRow)]
// pub struct SubmissionTera {
//   pub id: String,
//   pub title: String,
//   pub total_notes: i32,
//   pub submitted_at: String,
// }

// #[derive(Debug, Deserialize, Serialize, FromRow)]
// pub struct SubmittedNote {
//   pub id: Option<Uuid>,
//   pub notebook_id: Option<Uuid>,
//   pub title: Option<String>,
//   pub snippet: Option<String>,
//   pub content: Option<String>,
//   pub css_file_url: Option<String>,
//   pub css_file_hash: Option<String>,
//   pub note_url: Option<String>,
//   pub created_at: Option<NaiveDateTime>,
//   pub updated_at: Option<NaiveDateTime>,
// }


///////////////////////////////////////////////////////////////////////////////////////////////////


// USER RATINGS //////////////////////////////////////////////////////////////////////////////////


#[derive(Clone, Debug, Deserialize, Serialize, FromRow)]
pub struct UserNotebookRating {
  pub user_id: Uuid,
  pub notebook_id: Uuid,
  pub rating: f64,
  pub created_at: NaiveDateTime,
  pub updated_at: NaiveDateTime,
}

#[derive(Clone, Debug, Deserialize, Serialize, FromRow)]
pub struct UserNoteRating {
  pub user_id: Uuid,
  pub note_id: Uuid,
  pub rating: f64,
  pub created_at: NaiveDateTime,
  pub updated_at: NaiveDateTime,
}

// New rating structs for creating ratings
#[derive(Debug, Deserialize, Serialize)]
pub struct NewUserNotebookRating {
  pub user_id: Uuid,
  pub notebook_id: Uuid,
  pub rating: f64,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct NewUserNoteRating {
  pub user_id: Uuid,
  pub note_id: Uuid,
  pub rating: f64,
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// ENEX IMPORTS //////////////////////////////////////////////////////////////////////////////////


#[derive(Clone, Debug, Deserialize, Serialize, FromRow)]
pub struct EnexImport {
  pub id: Uuid,
  pub user_id: Uuid,
  pub filename: String,
  pub file_size: i64,
  pub status: String, // Will be serialized/deserialized as EnexImportStatus
  pub error_message: Option<String>,
  pub created_at: NaiveDateTime,
  pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EnexImportStatus {
  Uploaded,
  Parsing,
  Processing,
  Completed,
  Failed(String),
}

impl EnexImport {
  pub fn get_status(&self) -> EnexImportStatus {
    serde_json::from_str(&self.status).unwrap_or(EnexImportStatus::Uploaded)
  }

  pub fn set_status(&mut self, status: EnexImportStatus) {
    self.status = serde_json::to_string(&status).unwrap_or_else(|_| "uploaded".to_string());
  }
}

#[derive(Debug, Clone)]
pub struct EnexNotebook {
  pub guid: String,
  pub name: String,
  pub created: u64,
  pub updated: u64,
  pub notes: Vec<EnexNote>,
}

#[derive(Debug, Clone)]
pub struct EnexNote {
  pub guid: String,
  pub title: String,
  pub content: String,
  pub created: u64,
  pub updated: u64,
  pub resources: Option<Vec<EnexResource>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnexResource {
  pub data: String, // Base64 encoded
  pub mime_type: String,
  pub width: Option<i32>,
  pub height: Option<i32>,
  pub duration: Option<i32>,
  pub file_name: Option<String>,
  pub hash: Option<String>, // Hash from en-media element
}

#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct EnexProcessingProgress {
  pub import_id: Uuid,
  pub status: String,
  pub notebooks_processed: i32,
  pub notes_processed: i32,
  pub total_notebooks: Option<i32>,
  pub total_notes: Option<i32>,
  pub current_notebook: Option<String>,
  pub error_message: Option<String>,
  pub started_at: NaiveDateTime,
  pub updated_at: NaiveDateTime,
}