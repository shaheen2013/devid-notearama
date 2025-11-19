// IMPORTS ////////////////////////////////////////////////////

use actix_web::{error, http::StatusCode, HttpResponse, ResponseError};
use serde::Serialize;
use tera;

// ENUMS //////////////////////////////////////////////////////

#[derive(Debug)]
pub enum NotearamaWebError {
  ActixServer(String),
  Tera(String),
}

// STRUCTS ////////////////////////////////////////////////////

#[derive(Debug, Serialize)]
pub struct NotearamaWebErrorResponse {
    pub msg: String,
}

// IMPLEMENTATIONS ////////////////////////////////////////////

impl NotearamaWebError {
  fn error_response(&self) -> String {
    match self {
      NotearamaWebError::ActixServer(msg) => {
        println!("Actix Server Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::Tera(msg) => {
        println!("Tera Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
    }
  }
}

impl error::ResponseError for NotearamaWebError {
  fn status_code(&self) -> StatusCode {
    match self {
      NotearamaWebError::ActixServer(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Tera(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
    }
  }

  fn error_response(&self) -> HttpResponse {
      HttpResponse::build(self.status_code()).json(NotearamaWebErrorResponse {
        msg: self.error_response(),
      })
  }
}

impl std::fmt::Display for NotearamaWebError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "\x1b[31mERR: {}\x1b[0m Will exit with status code: {}", self.error_response(), self.status_code())
    }   
}

impl std::error::Error for NotearamaWebError {}

// Convert an Actix Web Error into a NotearamaError
impl From<actix_web::error::Error> for NotearamaWebError {
  fn from(err: actix_web::error::Error) -> Self {
      NotearamaWebError::ActixServer(err.to_string())
  }
}

// Convert a Tera Error into a NotearamaError
impl From<tera::Error> for NotearamaWebError {
  fn from(err: tera::Error) -> Self {
      NotearamaWebError::Tera(err.to_string())
  }
}
