use std::str::FromStr;

use actix_web::http::StatusCode;
use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Postgres, FromRow};
use std::{
  fmt::Write,
  io::Cursor,
};
use uuid::Uuid;
use xmltree::{Element as XmlElement};

use crate::{config_env::NOTEARAMA_BASE_URL, data::{UserToSubmission, COUNTRY_STATES}, db::query::{get_admin_by_email, get_first_notebook_id_for_notebook, get_user_by_email}, error::{ClientError, NotearamaWebError}, utilities::validations::{validate_email, validate_password, validate_phone_number}};


// STRUCT /////////////////////////////////////////////////////////////////////////////////////////


#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Admin {
  pub id: Option<Uuid>,
  pub email: Option<String>,
  pub role_id: Option<i32>,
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

#[derive(Debug, Deserialize, Serialize)]
pub struct AdminErrors {
  pub email: Option<String>,
  pub role_id: Option<String>,
  pub first_name: Option<String>,
  pub last_name: Option<String>,
  pub city: Option<String>,
  pub state: Option<String>,
  pub country: Option<String>,
  pub phone: Option<String>,
  pub mobile: Option<String>,
}

#[derive(Debug)]
pub enum AdminDataVerified {
  Admin(Admin),
  Errors(AdminErrors),
}


#[derive(Debug, Deserialize)] // Deserialize for SQLx, Serialize for Tera.
pub struct QueryManageAdmins {
  pub id: Option<Uuid>,
  pub email: Option<String>,
  pub role_id: Option<i32>,
  pub first_name: Option<String>,
  pub last_name: Option<String>,
  pub mobile: Option<String>,
  pub created_at: Option<NaiveDateTime>,
  pub updated_at: Option<NaiveDateTime>,
}

#[derive(Debug, Serialize)] // Deserialize for SQLx, Serialize for Tera.
pub struct TeraAdmin {
  pub id: Uuid,
  pub email: String,
  pub role: String,
  pub fullname: String,
  pub mobile: String,
  pub created_at: String,
  pub updated_at: String,
}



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

#[derive(Debug, Serialize)]
pub struct UserSearchResult {
  pub id: Uuid,
  pub email: String,
  pub name: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserErrors {
  pub email: Option<String>,
  pub email_verified: Option<String>,
  pub password: Option<String>,
  pub role_id: Option<String>,
  pub first_name: Option<String>,
  pub last_name: Option<String>,
  pub city: Option<String>,
  pub state: Option<String>,
  pub country: Option<String>,
  pub phone: Option<String>,
  pub mobile: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditUserErrors {
  pub email: Option<String>,
  pub email_verified: Option<String>,
  pub role_id: Option<String>,
  pub first_name: Option<String>,
  pub last_name: Option<String>,
  pub city: Option<String>,
  pub state: Option<String>,
  pub country: Option<String>,
  pub phone: Option<String>,
  pub mobile: Option<String>,
}

#[derive(Debug)]
pub enum UserDataVerifiedEdit {
  User(User),
  Errors(EditUserErrors),
}

#[derive(Debug)]
pub enum UserDataVerified {
  User(User),
  Errors(CreateUserErrors),
}


#[derive(Debug, Serialize)]
pub struct CreateAdmin {
  pub role: i32,
  pub email: String,
  pub first_name: String,
  pub last_name: String,
  pub phone: String,
  pub mobile: String,
  pub country: String,
  pub state: String,
  pub city: String,
}


#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct Submission {
  pub id: Uuid,
  pub user_id: Uuid,
  pub title: String,
  pub total_notes: Option<i32>,
  pub created_at: NaiveDateTime,
  pub updated_at: NaiveDateTime,
  pub submitted_at: NaiveDateTime,
}

#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct SubmissionTera {
  pub id: String,
  pub title: String,
  pub total_notes: i32,
  pub submitted_at: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, FromRow)]
pub struct SubmittedNote {
  pub id: Option<Uuid>,
  pub notebook_id: Option<Uuid>,
  pub title: Option<String>,
  pub snippet: Option<String>,
  pub content: Option<String>,
  pub css_file_url: Option<String>,
  pub css_file_hash: Option<String>,
  pub note_url: Option<String>,
  pub created_at: Option<NaiveDateTime>,
  pub updated_at: Option<NaiveDateTime>,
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

#[derive(Clone, Debug)]
pub struct SitemapXml {
  pub root: XmlElement,
}

#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct SitemapUser {
  pub sitemap: String,
}


#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct Collection {
  pub id: Option<Uuid>,
  pub user_id: Option<Uuid>,
  pub title: Option<String>,
  pub collection_url: Option<String>,
  pub views: Option<i64>,
  pub rating: Option<f64>,
  pub created_at: Option<NaiveDateTime>,
  pub updated_at: Option<NaiveDateTime>,
}

#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct CollectionNotebooks {
  collection_id: Uuid,
  notebook_id: Uuid,
}



#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct CollectionNotebookNoteIds {
  pub collection_id: Uuid,
  pub notebook_id: Uuid,
  pub note_id: Uuid,
}

#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct NoteUuid {
  pub id: Uuid,
}


#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct ContentNotebookLink {
  pub id: Uuid,
  pub first_note_id: Uuid,
  pub title: String,
  pub views: i64,
  pub updated_at: NaiveDateTime,
}


#[derive(Debug, Deserialize, Serialize)]
pub struct NotebookWithNotes {
  pub notebook: NotearamaNotebook,
  pub notes: Vec<NotearamaNote>,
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


#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct SubmissionJoinSubmittedNoteRow {
  pub submission_id: Uuid,
  pub user_id: Uuid,
  pub submission_title: String,
  pub total_notes: Option<i32>,
  pub submission_created_at: NaiveDateTime,
  pub submission_updated_at: NaiveDateTime,
  pub submitted_at: NaiveDateTime,

  pub id: Option<Uuid>,
  pub notebook_id: Option<Uuid>,
  pub title: Option<String>,
  pub content: Option<String>,
  pub snippet: Option<String>,
  pub css_file_url: Option<String>,
  pub css_file_hash: Option<String>,
  pub note_url: Option<String>,
  pub created_at: Option<NaiveDateTime>,
  pub updated_at: Option<NaiveDateTime>,
}


#[derive(Debug, Deserialize, Serialize)]
pub struct SubmissionWithNotes {
  pub submission: Submission,
  pub notes: Vec<SubmittedNote>,
}




#[derive(Debug, Deserialize, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct NotebookSearchResult {
    pub notebook_id: Uuid,
    pub notebook_title: String,
    pub notebook_category: Option<i32>,
    pub notebook_featured: Option<bool>,
    pub user_username: String,
    pub first_note_id: Option<Uuid>,
}




// IMPL ///////////////////////////////////////////////////////////////////////////////////////////


impl User {
  pub fn capitalize_first_char(&self) -> Option<char> {
    // Extract the first character, capitalize it, and return it
    match &self.first_name {
      Some(fname) => fname.chars().next().map(|first_char| first_char.to_uppercase().next().unwrap()),
      None => None,
    }
  }

  pub fn get_display_name(&self) -> String {
    match &self.first_name {
      ref name if **name == Some("New".to_string()) => "New-user".to_string(),
      name => name.clone().unwrap(),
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

  pub fn get_role_string(&self) -> String {
    match &self.role_id {
      Some(2) => "Publisher".to_string(),
      Some(3) => "Self-Publisher".to_string(),
      _ => "User".to_string(),
    }
  }

  pub fn get_username_ref(&self) -> Result<&str, NotearamaWebError> {
    match &self.username {
      Some(u) => Ok(u),
      None => {
        return Err(NotearamaWebError::ActixServer("Somehow, user has no custom id...".to_string()))
      }, 
    }
  }

  pub fn get_email_ref(&self) -> &str {
    match &self.email {
      Some(email) => email,
      None => "",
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

  pub fn validate_user_for_create(&self, _pool: &Pool<Postgres>) -> Result<UserDataVerified, NotearamaWebError> {
    let mut has_errors = false;

    let mut user_data_errors = CreateUserErrors {
      role_id: None, email_verified: None, email: None, password: None, first_name: None, last_name: None, phone: None, mobile: None, country: None, state: None, city: None,
    };

    // ROLE ID
    if let Some(role_id) = &self.role_id {
      let is_valid_role_id = match role_id {
        1 => true,
        2 => true,
        _=> false,
      };
      if !is_valid_role_id {
        has_errors = true;
        user_data_errors.role_id = Some("role id is invalid".to_string());
      }
    } else {
      has_errors = true;
      user_data_errors.role_id = Some("role id is required.".to_string());
    }

    // EMAIL VERIFIED
    if let None = &self.email_verified {
      has_errors = true;
      user_data_errors.email_verified = Some("email verification boolean is required.".to_string());
    }

    // EMAIL
    if let Some(em) = &self.email {
      if !validate_email(em) {
        has_errors = true;
        user_data_errors.email = Some("email is invalid.".to_string());
      }
    } else {
      has_errors = true;
      user_data_errors.email = Some("email is required.".to_string());
    }

    // PASSWORD
    if let Some(pass) = &self.password {
      if !validate_password(pass) {
        has_errors = true;
        user_data_errors.password = Some("password is invalid.".to_string());
      }
    } else {
      has_errors = true;
      user_data_errors.password = Some("password is required.".to_string());
    }

    // FIRST NAME
    if let Some(fname) = &self.first_name {
      if !fname.len() <= 96 {
        has_errors = true;
        user_data_errors.first_name = Some("first name must have a maximum of 96 characters.".to_string());
      }
    } else {
      has_errors = true;
      user_data_errors.first_name = Some("first name is required.".to_string());
    }

    // LAST NAME
    if let Some(lname) = &self.last_name {
      if !lname.len() <= 96 {
        has_errors = true;
        user_data_errors.last_name = Some("last name must have a maximum of 96 characters.".to_string());
      }
    } else {
      has_errors = true;
      user_data_errors.last_name = Some("last name is required.".to_string());
    }

    // PHONE
    if let Some(ph) = &self.phone {
      if !validate_phone_number(ph)? {
        has_errors = true;
        user_data_errors.phone = Some("phone number is invalid.".to_string());
      }
    }

    // MOBILE
    if let Some(mob) = &self.mobile {
      if !validate_phone_number(mob)? {
        has_errors = true;
        user_data_errors.mobile = Some("mobile number is invalid.".to_string());
      }
    } else {
      has_errors = true;
      user_data_errors.mobile = Some("mobile number is required.".to_string());
    }

    // COUNTRY
    let mut given_country: Option<String> = None;
    if let Some(cty) = &self.country {
      if validate_country(cty) {
        given_country = Some(cty.clone());
      } else {
        has_errors = true;
        user_data_errors.country = Some("country is invalid.".to_string());
      }
    } else {
      has_errors = true;
      user_data_errors.country = Some("country is required.".to_string());
    }

    // STATE
    if let Some(st) = &self.state {
      if let Some(country) = &given_country {
        if !validate_state(country, st) {
          has_errors = true;
          user_data_errors.state = Some("state is invalid.".to_string());
        }
      } else {
        has_errors = true;
        user_data_errors.state = Some("state could not be verified without country.".to_string());
      }
    } else {
      has_errors = true;
      user_data_errors.state = Some("state is required.".to_string());
    }

    // CITY
    if let Some(city) = &self.city {
      if !city.len() <= 96 {
        has_errors = true;
        user_data_errors.city = Some("city must have a maximum of 96 characters.".to_string());
      }
    } else {
      has_errors = true;
      user_data_errors.city = Some("city is required.".to_string());
    }

    if has_errors {
      return Ok(UserDataVerified::Errors(user_data_errors));
    } else {
      return Ok(UserDataVerified::User(self.clone()));
    }
  }


  pub async fn validate_user_for_edit(&self, pool: &Pool<Postgres>) -> Result<UserDataVerifiedEdit, NotearamaWebError> {
    let mut has_errors = false;

    let mut user_data_errors = EditUserErrors {
      role_id: None, email_verified: None, email: None, first_name: None, last_name: None, phone: None, mobile: None, country: None, state: None, city: None,
    };

    // ROLE ID
    if let Some(role_id) = &self.role_id {
      let is_valid_role_id = match role_id {
        1 => true,
        2 => true,
        _=> false,
      };
      if !is_valid_role_id {
        has_errors = true;
        user_data_errors.role_id = Some("role id is invalid".to_string());
      }
    }

    // EMAIL VERIFIED. No need to verify. IF we made it this far, it is a boolean.

    // EMAIL
    if let Some(em) = &self.email {
      if !validate_email(em) {
        has_errors = true;
        user_data_errors.email = Some("email is invalid.".to_string());
      } else {
        if let Ok(_u) = get_user_by_email(pool, em).await {
          has_errors = true;
          user_data_errors.email = Some("email is invalid.".to_string());
        }
      }
    }

    // FIRST NAME
    if let Some(fname) = &self.first_name {
      if !fname.len() <= 96 {
        has_errors = true;
        user_data_errors.first_name = Some("first name must have a maximum of 96 characters.".to_string());
      }
    }

    // LAST NAME
    if let Some(lname) = &self.last_name {
      if !lname.len() <= 96 {
        has_errors = true;
        user_data_errors.last_name = Some("last name must have a maximum of 96 characters.".to_string());
      }
    }

    // PHONE
    if let Some(ph) = &self.phone {
      if !validate_phone_number(ph)? {
        has_errors = true;
        user_data_errors.phone = Some("phone number is invalid.".to_string());
      }
    }

    // MOBILE
    if let Some(mob) = &self.mobile {
      if !validate_phone_number(mob)? {
        has_errors = true;
        user_data_errors.mobile = Some("mobile number is invalid.".to_string());
      }
    }

    // COUNTRY
    let mut given_country: Option<String> = None;
    if let Some(cty) = &self.country {
      if validate_country(cty) {
        given_country = Some(cty.clone());
      } else {
        has_errors = true;
        user_data_errors.country = Some("country is invalid.".to_string());
      }
    }

    // STATE
    if let Some(st) = &self.state {
      if let Some(country) = &given_country {
        if !validate_state(country, st) {
          has_errors = true;
          user_data_errors.state = Some("state is invalid.".to_string());
        }
      } else {
        has_errors = true;
        user_data_errors.state = Some("state could not be verified without country.".to_string());
      }
    }

    // CITY
    if let Some(city) = &self.city {
      if !city.len() <= 96 {
        has_errors = true;
        user_data_errors.city = Some("city must have a maximum of 96 characters.".to_string());
      }
    }

    if has_errors {
      return Ok(UserDataVerifiedEdit::Errors(user_data_errors));
    } else {
      return Ok(UserDataVerifiedEdit::User(self.clone()));
    }
  }
  


  pub fn to_search_result(&self) -> Result<UserSearchResult, NotearamaWebError> {
    let user_id = match &self.id {
      Some(id) => id.clone(),
      None => {
        return Err(NotearamaWebError::ActixServer("User is malformed.".to_string()));
      },
    };

    let user_email = match &self.email {
      Some(email) => email.clone(),
      None => {
        return Err(NotearamaWebError::ActixServer("User is malformed.".to_string()));
      },
    };

    let user_fname = match &self.first_name {
      Some(fname) => fname.as_str(),
      None => {
        return Err(NotearamaWebError::ActixServer("User is malformed.".to_string()));
      },
    };

    let user_lname = match &self.last_name {
      Some(lname) => lname.as_str(),
      None => {
        return Err(NotearamaWebError::ActixServer("User is malformed.".to_string()));
      },
    };

    let user_fullname = format!("{} {}", user_fname, user_lname);

    Ok(
      UserSearchResult { id: user_id, email: user_email, name: user_fullname }
    )
  }

  pub fn publisher_for_tera(&self) -> Result<UserToSubmission, NotearamaWebError> {
    let first_name = match &self.first_name {
      Some(fname) => fname.clone(),
      None => {
        return Err(NotearamaWebError::ActixServer("User does not have a valid first_name.".to_string()));
      },
    };

    let last_name = match &self.last_name {
      Some(lname) => lname.clone(),
      None => {
        return Err(NotearamaWebError::ActixServer("User does not have a valid last_name.".to_string()));
      },
    };

    let fullname = format!("{} {}", first_name, last_name);

    let email = match &self.email {
      Some(e) => e.clone(),
      None => {
        return Err(NotearamaWebError::ActixServer("User does not have a valid email.".to_string()));
      },
    };

    Ok(UserToSubmission { email, fullname })
  }

  pub fn create_sitemap(&self, ts: Option<NaiveDateTime>) -> Result<String, NotearamaWebError> {
    let username: &str = self.get_username_ref()?;
    let now = match ts {
      Some(ts) => {
        ts
      },
      None => Utc::now().naive_utc(),
    };

    Ok(format!(
"  <sitemap>
    <loc>{}/sitemaps/{}.xml</loc>
    <lastmod>{}</lastmod>
  </sitemap>",
    &(*NOTEARAMA_BASE_URL), username, now))
  }

}


impl Admin {
  pub fn get_id(&self) -> Result<Uuid, NotearamaWebError> {
    match self.id {
      Some(id) => Ok(id),
      None => Err(NotearamaWebError::ActixServer("Admin id not returned.".to_string())),
    }
  }

  pub fn is_super_admin(&self) -> bool {
    match self.role_id {
      Some(2) => true,
      _ => false,
    }
  }

  pub fn get_fullname(&self) -> Result<String, NotearamaWebError> {
    match (&self.first_name, &self.last_name) {
      (Some(fname), Some(lname)) => {
        Ok(format!("{} {}", fname, lname))
      },
      (Some(fname), None) => {
        Ok(fname.clone())
      },
      (None, Some(lname)) => {
        Ok(lname.clone())
      },
      (None, None) => {
        Err(NotearamaWebError::ActixServer("Admin name values not returned.".to_string()))
      }
    }
  }

  pub fn capitalize_first_char(&self) -> Option<char> {
    // Extract the first character, capitalize it, and return it
    match &self.first_name {
      Some(fname) => fname.chars().next().map(|first_char| first_char.to_uppercase().next().unwrap()),
      None => None,
    }
  }

  pub fn get_display_name(&self) -> String {
    match &self.first_name {
      ref name if **name == Some("New".to_string()) => "New-user".to_string(),
      name => name.clone().unwrap(),
    }
  }

  pub fn validate_username(&self) -> bool {
    let mut is_valid_name: bool = true;

    let first = match &self.first_name {
      Some(fname) => fname as &str,
      None => "New",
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

  pub fn validate_country(&self) -> Result<bool, NotearamaWebError> {
    if let Some(cty) = &self.country {
      let states_map = COUNTRY_STATES.as_ref();

      match states_map.get(cty) {
        Some(_) => {
          // country is set and valid.
          return Ok(true);
        },
        None => {
          // country is not valid.
          return Err(NotearamaWebError::Client( ClientError { error: "Country is not valid.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() }));
        },
      };
    }
    // country was not set.
    Ok(false)
  }

  pub fn validate_state(&self) -> Result<bool, NotearamaWebError> {
    if let Some(cty) = &self.country {
      let states_map = COUNTRY_STATES.as_ref();

      let states = match states_map.get(cty) {
        Some(v) => v.states.clone(),
        None => Vec::new(),
      };

      if let Some(st) = &self.state {
        for state in states {
          if &state == st {
            // state is valid.
            return Ok(true);
          }
        }
        // state was set but value is invalid.
        return Err(NotearamaWebError::Client( ClientError { error: "State is not valid.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() }));
      } else {
        // state field was not set.
        return Ok(false);
      }
    }
    return Ok(false);
  }

  pub fn get_email(&self) -> Result<&str, NotearamaWebError> {
    match &self.email {
      Some(email) => Ok(email),
      None => Err(NotearamaWebError::ActixServer("Admin email not returned.".to_string()))
    }
  }

  pub fn get_role_string(&self) -> String {
    match &self.role_id {
      Some(2) => "Super-Admin".to_string(),
      _ => "Admin".to_string(),
    }
  }

  pub fn get_last_name(&self) -> Result<&str, NotearamaWebError> {
    match &self.last_name {
      Some(opt) => Ok(opt),
      None => Err(NotearamaWebError::ActixServer("Admin last_name not returned.".to_string()))
    }
  }

  pub fn get_city(&self) -> Result<&str, NotearamaWebError> {
    match &self.city {
      Some(opt) => Ok(opt),
      None => Err(NotearamaWebError::ActixServer("Admin city not returned.".to_string()))
    }
  }

  pub fn get_state(&self) -> Result<&str, NotearamaWebError> {
    match &self.state {
      Some(opt) => Ok(opt),
      None => Err(NotearamaWebError::ActixServer("Admin state not returned.".to_string()))
    }
  }

  pub fn get_country(&self) -> Result<&str, NotearamaWebError> {
    match &self.country {
      Some(opt) => Ok(opt),
      None => Err(NotearamaWebError::ActixServer("Admin country not returned.".to_string()))
    }
  }

  pub fn get_phone(&self) -> Result<&str, NotearamaWebError> {
    match &self.phone {
      Some(opt) => Ok(opt),
      None => Err(NotearamaWebError::ActixServer("Admin phone not returned.".to_string()))
    }
  }

  pub fn get_mobile(&self) -> Result<&str, NotearamaWebError> {
    match &self.mobile {
      Some(opt) => Ok(opt),
      None => Err(NotearamaWebError::ActixServer("Admin mobile not returned.".to_string()))
    }
  }

  pub async fn validate_all(&self, pool: &Pool<Postgres>) -> Result<AdminDataVerified, NotearamaWebError> {
    println!("THE INPUT DATA: {:?}", self);
    
    
    let mut has_errors: bool = false;
    let mut errors = AdminErrors {
      role_id: None,
      email: None,
      first_name: None,
      last_name: None,
      phone: None,
      mobile: None,
      country: None,
      state: None,
      city: None,
    };

    if let Some(role_id) = &self.role_id {
      if !(*role_id == 1 || *role_id == 2) {
        has_errors = true;
        errors.role_id = Some("Invalid role id was given.".to_string());
      }
    }

    if let Some(submitted_email) = &self.email {
      if !validate_email(&submitted_email) {
        has_errors = true;
        errors.email = Some("email is invalid.".to_string());
      }

      let existing_admin_with_submitted_email = get_admin_by_email(pool, &submitted_email).await;

      println!("RESULT FROM ADMIN EMAIL: {:?}", existing_admin_with_submitted_email);
      // 409
      if let Ok(_found_admin) = existing_admin_with_submitted_email {
        has_errors = true;
        errors.email = Some("email is invalid.".to_string());
      }
    }

    if let Some(first_name) = &self.first_name {
      if first_name.len() > 96 {
        has_errors = true;
        errors.first_name = Some("first name must contain a maximum of 96 characters.".to_string());
      }
    }

    if let Some(last_name) = &self.last_name {
      if last_name.len() > 96 {
        has_errors = true;
        errors.last_name = Some("last name must contain a maximum of 96 characters.".to_string());
      }
    }

    if let Some(phone) = &self.phone {
      println!("INPUT PHONE: {}", phone);
      if !validate_phone_number(phone)? {
        has_errors = true;
        errors.phone = Some("phone number is invalid.".to_string());
      }
    }

    if let Some(mobile) = &self.mobile {
      if !validate_phone_number(mobile)? {
        has_errors = true;
        errors.mobile = Some("mobile number is invalid.".to_string());
      }
    }

    if let Some(_country) = &self.country {
      if let Err(_) = self.validate_country() {
        has_errors = true;
        errors.country = Some("country is not valid.".to_string());
      }
    }

    if let Some(_state) = &self.state {
      if let Err(_) = self.validate_state() {
        has_errors = true;
        errors.state = Some("state is not valid.".to_string());
      }
    }

    if let Some(city) = &self.city {
      if city.len() > 96 {
        has_errors = true;
        errors.city = Some("city must contain a maximum of 96 characters.".to_string());
      }
    }

    if has_errors {
      return Ok(AdminDataVerified::Errors(errors));
    } else {
      return Ok(AdminDataVerified::Admin(self.clone()));
    }
  }
}


impl QueryManageAdmins {
  pub fn get_fullname(&self) -> String {
    match (&self.first_name, &self.last_name) {
      (Some(fname), Some(lname)) => {
        format!("{} {}", fname, lname)
      },
      (Some(fname), None) => {
        fname.clone()
      },
      (None, Some(lname)) => {
        lname.clone()
      },
      (None, None) => {
        "".to_string()
      }
    }
  }

  pub fn get_role_string(&self) -> String {
    match &self.role_id {
      Some(2) => "Super-Admin".to_string(),
      _ => "Admin".to_string(),
    }
  }

  pub fn to_tera_admins(&self) -> TeraAdmin {
    let id = match &self.id {
      Some(i) => *i,
      None => Uuid::nil(),
    };

    let email = match &self.email {
      Some(email) => email.clone(),
      None => "".to_string(),
    };

    let role = self.get_role_string();
    let fullname = self.get_fullname();

    let mobile = match &self.mobile {
      Some(mobile) => mobile.clone(),
      None => "".to_string()
    };

    let created_at = match &self.created_at {
      Some(cts) => cts.format("%B %d, %Y at %I:%M %p").to_string(),
      None => "".to_string()
    };

    let updated_at = match &self.updated_at {
      Some(uts) => uts.format("%B %d, %Y at %I:%M %p").to_string(),
      None => "".to_string()
    };

    TeraAdmin {
      id: id,
      email,
      role,
      fullname,
      mobile,
      created_at,
      updated_at
    }
  }
}


impl Submission {
  pub fn to_tera(&self) -> Result<SubmissionTera, NotearamaWebError> {
    let id: String = self.id.to_string();
    let title = self.title.clone();
    let total_notes = self.total_notes.unwrap_or(0);
    let submitted_at = self.submitted_at.to_string();

    Ok(SubmissionTera { id, title, total_notes, submitted_at })
  }

  pub fn get_uuid_owned(&self) -> Uuid {
    self.id.clone()
  }

  pub fn get_user_id_owned(&self) -> Uuid {
    self.user_id.clone()
  }

  pub fn to_notebook(&self, category_id: i32, featured: bool) -> NotearamaNotebook {
    let now: NaiveDateTime = Utc::now().naive_utc();

    NotearamaNotebook {
      id: Some(self.id.clone()),
      user_id: Some(self.user_id.clone()),
      title: Some(self.title.clone()),
      notebook_url: None,
      category: Some(category_id),
      featured: Some(featured),
      total_notes: Some(self.total_notes.unwrap_or(0)),
      views: Some(0),
      rating: Some(0.0),
      platform_created_at: Some(self.created_at.clone()),
      platform_updated_at: Some(self.updated_at.clone()),
      created_at: Some(now.clone()),
      updated_at: Some(now),
    }
  }
}


impl SubmittedNote {
  pub fn get_notebook_id_owned(&self) -> Result<String, NotearamaWebError> {
    match &self.notebook_id {
      Some(nb_id) => Ok(nb_id.to_string()),
      None => Err(NotearamaWebError::ActixServer("SubmittedNote::get_notebook_id_owned -> note does not have a notebook id.".to_string()))
    }
  }

  pub fn get_note_id_owned(&self) -> Result<String, NotearamaWebError> {
    match &self.id {
      Some(id) => Ok(id.to_string()),
      None => Err(NotearamaWebError::ActixServer("SubmittedNote::get_note_id_owned -> note does not have an id.".to_string()))
    }
  }


  pub fn to_note(&self, username: &str) -> Result<NotearamaNote, NotearamaWebError> {
    let now: NaiveDateTime = Utc::now().naive_utc();
    let notebook_id: String = self.get_notebook_id_owned()?;
    let note_id: String = self.get_note_id_owned()?;
    let note_url: String = format!("{}/{}/notebook/{}/note/{}", &(*NOTEARAMA_BASE_URL), username, &notebook_id, &note_id);

    Ok(NotearamaNote {
      id: Some(Uuid::from_str(&note_id)?),
      notebook_id: Some(Uuid::from_str(&notebook_id)?),
      views: Some(0),
      rating: Some(0.0),
      title: self.title.clone(),
      content: self.content.clone(),
      snippet: self.snippet.clone(),
      css_file_hash: self.css_file_hash.clone(),
      css_file_url: self.css_file_url.clone(),
      note_url: Some(note_url),
      platform_created_at: self.created_at.clone(),
      platform_updated_at: self.updated_at.clone(),
      created_at: Some(now.clone()),
      updated_at: Some(now),
    })
  }


}


impl Category {
  pub fn get_id_owned(&self) -> i32 {
    match &self.id {
      Some(id) => *id,
      None => -1,
    }
  }

  pub fn get_category_owned(&self) -> String {
    match &self.category {
      Some(cat) => cat.clone(),
      None => "".to_string(),
    }
  }

  pub fn get_category_ref(&self) -> &str {
    match &self.category {
      Some(cat) => cat,
      None => "",
    }
  }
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

  pub async fn to_content_links(&self, pool: &Pool<Postgres>) -> Result<ContentNotebookLink, NotearamaWebError> {
    let id = match &self.id {
      Some(id) => id.clone(),
      None => return Err(NotearamaWebError::ActixServer("NotearamaNotebook::to_content_links -> Notebook does not have a valid id.".to_string())),
    };

    let first_note_id: Uuid = get_first_notebook_id_for_notebook(pool, &id).await?;

    let title = match &self.title {
      Some(t) => t.clone(),
      None => return Err(NotearamaWebError::ActixServer("NotearamaNotebook::to_content_links -> Notebook does not have a valid title.".to_string())),
    };

    let views = match &self.views {
      Some(t) => *t,
      None => return Err(NotearamaWebError::ActixServer("NotearamaNotebook::to_content_links -> Notebook does not have a valid views value.".to_string())),
    };

    let updated_at = match &self.updated_at {
      Some(ua) => ua.clone(),
      None => return Err(NotearamaWebError::ActixServer("NotearamaNotebook::to_content_links -> Notebook does not have a valid updated_at.".to_string())),
    };

    Ok(ContentNotebookLink {
      id,
      first_note_id,
      title,
      views,
      updated_at,
    })
  }


}


impl Sitemap {
  pub fn new_urlset(
      username: &str,
      notes: &[NotearamaNote],
      collections: Option<Vec<CollectionNotebookNoteIds>>,
  ) -> Result<String, NotearamaWebError> {
      // Estimate bytes for <urlset>, XML header, etc.
      let mut bytes_to_allocate: usize = 512;

      // Notes contribution
      for note in notes {
          if let Some(url) = &note.note_url {
              bytes_to_allocate += url.len() + 16; // <loc>...</loc>
          }

          if note.updated_at.is_some() {
              bytes_to_allocate += 56; // timestamp + tags
          }

          bytes_to_allocate += 24; // For <url> wrapper tags and indentation
      }

      // Collections contribution
      if let Some(ref ids) = collections {
          let est_collection_url_len = 204;
          let xml_tags_len = 24; // <url> + <loc> + <lastmod> + indent
          bytes_to_allocate += ids.len() * (est_collection_url_len + xml_tags_len);
      }

      // Build string with preallocated size
      let mut output = String::with_capacity(bytes_to_allocate);

      // XML preamble
      write!(
          output,
          r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
"#
      )?;

      // Add notes
      for note in notes {
          if let Some(url) = &note.note_url {
              write!(
                  output,
                  "  <url>\n    <loc>{}</loc>\n",
                  escape_xml(url)
              )?;
          }

          if let Some(lastmod) = note.updated_at {
              write!(
                  output,
                  "    <lastmod>{}</lastmod>\n",
                  lastmod.format("%Y-%m-%dT%H:%M:%S")
              )?;
          }

          output.push_str("  </url>\n");
      }

      // Add collections
      if let Some(ids) = collections {
          let now = Utc::now().naive_utc(); // reuse one timestamp for all

          for id_set in ids {
              let url = format!(
                  "{}/collection/{}/notebook/{}/note/{}",
                  username, id_set.collection_id, id_set.notebook_id, id_set.note_id
              );

              write!(
                  output,
                  "  <url>\n    <loc>{}</loc>\n    <lastmod>{}</lastmod>\n  </url>\n",
                  escape_xml(&url),
                  now.format("%Y-%m-%dT%H:%M:%S")
              )?;
          }
      }

      // Close root tag
      output.push_str("</urlset>\n");

      Ok(output)
  }

  pub fn get_sitemap_owned(&self) -> String {
    match &self.sitemap {
      Some(sm) => sm.clone(),
      None => "".to_string(),
    }
  }

  pub fn get_sitemap_ref(&self) -> &str {
    match &self.sitemap {
      Some(sm) => sm,
      None => "",
    }
  }

  pub fn get_sitemap_as_xmltree(&self) -> SitemapXml {
    let mut cursor: Cursor<&str> = Cursor::new(self.get_sitemap_ref());
    let root: XmlElement = XmlElement::parse(&mut cursor).expect("Sitemap::get_sitemap_as_xmltree -> Failed to parse XML sitemap");
    SitemapXml { root }
  }
}


impl Collection {

}


  // pub fn new(content: &str) -> Self {
  //   // First replace the unicode no-break-space with the HTML Entity. (A concern with codeblocks)
  //   //let content_processed = content.replace('\u{00A0}', "&nbsp;");
  //   let mut cursor = std::io::Cursor::new(content);
  //   let root = XmlElement::parse(&mut cursor).expect("Failed to parse ENEX content");
  //   Self { root }
  // }



///////////////////////////////////////////////////////////////////////////////////////////////////


// FUNCTIONS //////////////////////////////////////////////////////////////////////////////////////

pub fn validate_country(country: &str) -> bool {
  let states_map = COUNTRY_STATES.as_ref();

  match states_map.get(country) {
    Some(_) => {
      // country is set and valid.
      return true;
    },
    None => {
      // country is not valid.
      return false;
    },
  };
}

pub fn validate_state(country: &str, state: &str) -> bool {
  let states_map = COUNTRY_STATES.as_ref();

  let states = match states_map.get(country) {
    Some(v) => v.states.clone(),
    None => Vec::new(),
  };

  for st in states {
    if state == st {
      // state is valid.
      return true;
    }
  }

  false
}

pub fn escape_xml(input: &str) -> String {
    input
        .replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace("\"", "&quot;")
        .replace("'", "&apos;")
}


///////////////////////////////////////////////////////////////////////////////////////////////////