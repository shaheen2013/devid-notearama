// IMPORTS ////////////////////////////////////////////////////

use actix_web::{error, http::StatusCode, HttpResponse, ResponseError};
use argon2::password_hash::errors::Error as ArgonError;
use aws_smithy_runtime_api::client::result::SdkError as AwsSdkError;
use aws_smithy_types::byte_stream::error::Error as ByteStreamError;
use redis::RedisError;
use serde::{Serialize, Deserialize};
use serde_json::Error as SerdeJsonError;
use std::fmt::Error as StdFormatError;
use tera;
use uuid::Error as UuidError;

use std::{
  fmt::Display,
  string::FromUtf8Error
};

use jsonwebtoken::errors::Error as JsonWebTokenError;
use reqwest::Error as ReqwestError;
use regex::Error as RegexError;


// ENUMS //////////////////////////////////////////////////////

#[derive(Debug)]
pub enum NotearamaWebError {
  ActixServer(String),
  Argon(String),
  AwsError(String),
  ByteStream(String),
  Client(ClientError),
  Format(String),
  JsonWebToken(String),
  Redis(String),
  Regex(String),
  Reqwest(String),
  SerdeJson(String),
  Sqlx(String),
  Tera(String),
  Utf8(String),
  Uuid(String),
}

// STRUCTS ////////////////////////////////////////////////////

#[derive(Debug, Serialize)]
pub struct NotearamaWebErrorResponse {
    pub msg: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ClientError {
  pub error: String,
  pub status: u16,
}

// IMPLEMENTATIONS ////////////////////////////////////////////

impl NotearamaWebError {
  fn error_response(&self) -> String {
    match self {
      NotearamaWebError::ActixServer(msg) => {
        eprintln!("Actix Server Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::Client(err) => {
        eprintln!("HTTP Error: {:?}", err.error);
        err.error.clone().into()
      },
      NotearamaWebError::Redis(msg) => {
        eprintln!("Redis Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::Sqlx(msg) => {
        eprintln!("Sqlx Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::Tera(msg) => {
        eprintln!("Tera Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::SerdeJson(msg) => {
        eprintln!("Serde Json Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::Utf8(msg) => {
        eprintln!("UTF-8 Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::JsonWebToken(msg) => {
        eprintln!("JSON web-token Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::Reqwest(msg) => {
        eprintln!("Request Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::Regex(msg) => {
        eprintln!("Regex Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::Argon(msg) => {
        eprintln!("Argon Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::AwsError(msg) => {
        eprintln!("AWS SDK Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::ByteStream(msg) => {
        eprintln!("Bytestream Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::Uuid(msg) => {
        eprintln!("UUID Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::Format(msg) => {
        eprintln!("Formatting Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
    }
  }
}

impl error::ResponseError for NotearamaWebError {
  fn status_code(&self) -> StatusCode {
    match self {
      NotearamaWebError::ActixServer(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Argon(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::AwsError(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::ByteStream(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Client(err) => err.status_code(),
      NotearamaWebError::Format(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Redis(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Sqlx(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Tera(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::SerdeJson(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Utf8(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::JsonWebToken(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Reqwest(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Regex(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Uuid(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
    }
  }

  fn error_response(&self) -> HttpResponse {
      HttpResponse::build(self.status_code()).json(NotearamaWebErrorResponse {
        msg: self.error_response(),
      })
  }
}

impl ClientError {
  fn status_code(&self) -> StatusCode {
    match self.status {
      400 => StatusCode::BAD_REQUEST,
      401 => StatusCode::UNAUTHORIZED,
      403 => StatusCode::FORBIDDEN,
      409 => StatusCode::CONFLICT,
      422 => StatusCode::UNPROCESSABLE_ENTITY,
      _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
  }

  #[allow(dead_code)]
  fn error_response(&self) -> HttpResponse {
      // Return a JSON response with the error message
      HttpResponse::build(self.status_code())
      .json(NotearamaWebErrorResponse {
        msg: self.error.clone(),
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
impl From<RedisError> for NotearamaWebError {
  fn from(err: RedisError) -> Self {
      NotearamaWebError::Redis(err.to_string())
  }
}

// Convert a Tera Error into a NotearamaError
impl From<tera::Error> for NotearamaWebError {
  fn from(err: tera::Error) -> Self {
      NotearamaWebError::Tera(err.to_string())
  }
}

impl From<sqlx::Error> for NotearamaWebError {
  fn from(err: sqlx::Error) -> Self {
      NotearamaWebError::Sqlx(err.to_string())
  }
}

impl From<SerdeJsonError> for NotearamaWebError {
  fn from(err: SerdeJsonError) -> Self {
      NotearamaWebError::SerdeJson(err.to_string())
  }
}

impl From<FromUtf8Error> for NotearamaWebError {
  fn from(err: FromUtf8Error) -> Self {
      NotearamaWebError::Utf8(err.to_string())
  }
}

impl From<ReqwestError> for NotearamaWebError {
  fn from(err: ReqwestError) -> Self {
      NotearamaWebError::Reqwest(err.to_string())
  }
}

impl From<JsonWebTokenError> for NotearamaWebError {
  fn from(err: JsonWebTokenError) -> Self {
      NotearamaWebError::JsonWebToken(err.to_string())
  }
}

impl From<RegexError> for NotearamaWebError {
  fn from(err: RegexError) -> Self {
      NotearamaWebError::Regex(err.to_string())
  }
}

impl From<ArgonError> for NotearamaWebError {
  fn from(err: ArgonError) -> Self {
      NotearamaWebError::Regex(err.to_string())
  }
}

impl<E: Display, R: std::fmt::Debug> From<AwsSdkError<E, R>> for NotearamaWebError {
  fn from(err: AwsSdkError<E, R>) -> Self {
      NotearamaWebError::AwsError(err.to_string())
  }
}

impl From<ByteStreamError> for NotearamaWebError {
    fn from(err: ByteStreamError) -> Self {
        NotearamaWebError::ByteStream(err.to_string())
    }
}

impl From<UuidError> for NotearamaWebError {
    fn from(err: UuidError) -> Self {
        NotearamaWebError::Uuid(err.to_string())
    }
}

impl From<StdFormatError> for NotearamaWebError {
    fn from(err: StdFormatError) -> Self {
        NotearamaWebError::Format(err.to_string())
    }
}