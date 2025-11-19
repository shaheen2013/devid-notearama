// IMPORTS ////////////////////////////////////////////////////

use actix_web::{error, http::StatusCode, HttpResponse, ResponseError};
use actix_multipart::MultipartError;
use argon2::password_hash::errors::Error as ArgonError;
use aws_smithy_runtime_api::client::result::SdkError as AwsSdkError;
use aws_smithy_types::byte_stream::error::Error as ByteStreamError;
use jsonwebtoken::errors::Error as JsonWebTokenError;


use redis::RedisError;
use reqwest::Error as ReqwestError;
use serde::Serialize;
use serde_json::Error as SerdeJsonError;
use serde_urlencoded::de::Error as SerdeUrlDecodeError;
use std::{
  fmt::Display,
  io::Error as IoError,
  net::AddrParseError,
  string::FromUtf8Error,
  time::SystemTimeError
};
use tera;
use thrift::Error as ThriftError;
use uuid::Error as UuidError;


use crate::utilities::client::ClientError;


// ENUMS //////////////////////////////////////////////////////

#[derive(Debug)]
pub enum NotearamaWebError {
  ActixServer(String),
  Argon(String),
  AwsError(String),
  ByteStream(String),
  Client(ClientError),
  Io(String),
  JsonWebToken(String),
  Multipart(String),
  Network(String),
  Redis(String),
  Reqwest(String),
  SerdeJson(String),
  #[allow(dead_code)]
  SerdeUrl(String),
  Sqlx(String),
  #[allow(dead_code)]
  SysTime(String),
  Tera(String),
  #[allow(dead_code)]
  Thrift(String),
  Utf8(String),
  Uuid(String),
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
        eprintln!("Actix Server Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::Argon(msg) => {
        eprintln!("Argon2 Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::JsonWebToken(msg) => {
        eprintln!("JSON web-token Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::Redis(msg) => {
        eprintln!("Redis Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::Reqwest(msg) => {
        eprintln!("Request Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::SerdeJson(msg) => {
        eprintln!("Serde Json Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::SerdeUrl(msg) => {
        eprintln!("Serde Url Error: {:?}", msg);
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
      NotearamaWebError::Utf8(msg) => {
        eprintln!("UTF-8 Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::Client(err) => {
        eprintln!("HTTP Error: {:?}", err.error);
        err.error.clone().into()
      },
      NotearamaWebError::Io(msg) => {
        eprintln!("IO Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::SysTime(msg) => {
        eprintln!("SysTime Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::Thrift(msg) => {
        eprintln!("Thrift Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::Multipart(msg) => {
        eprintln!("Multipart Error: {:?}", msg);
        "INTERNAL SERVER ERROR".into()
      },
      NotearamaWebError::Network(msg) => {
        eprintln!("Network Error: {:?}", msg);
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
    }
  }
}

impl error::ResponseError for NotearamaWebError {
  fn status_code(&self) -> StatusCode {
    match self {
      NotearamaWebError::ActixServer(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Argon(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Client(err) => err.status_code(),
      NotearamaWebError::Io(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::JsonWebToken(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Redis(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Reqwest(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::SerdeJson(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::SerdeUrl(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Sqlx(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Tera(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Utf8(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::SysTime(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Thrift(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Multipart(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Network(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::AwsError(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::ByteStream(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
      NotearamaWebError::Uuid(_msg) => StatusCode::INTERNAL_SERVER_ERROR,
    }
  }

  fn error_response(&self) -> HttpResponse {
      HttpResponse::build(self.status_code()).json(NotearamaWebErrorResponse {
        msg: self.error_response(),
      })
  }
}

impl std::fmt::Display for ClientError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
      write!(f, "{:?}", self)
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

impl From<FromUtf8Error> for NotearamaWebError {
  fn from(err: FromUtf8Error) -> Self {
      NotearamaWebError::Utf8(err.to_string())
  }
}

impl From<SerdeJsonError> for NotearamaWebError {
  fn from(err: SerdeJsonError) -> Self {
      NotearamaWebError::SerdeJson(err.to_string())
  }
}

impl From<ArgonError> for NotearamaWebError {
  fn from(err: ArgonError) -> Self {
      NotearamaWebError::Argon(err.to_string())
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

impl From<IoError> for NotearamaWebError {
  fn from(err: IoError) -> Self {
      NotearamaWebError::Io(err.to_string())
  }
}

impl From<SerdeUrlDecodeError> for NotearamaWebError {
  fn from(err: SerdeUrlDecodeError) -> Self {
      NotearamaWebError::Io(err.to_string())
  }
}

impl From<SystemTimeError> for NotearamaWebError {
  fn from(err: SystemTimeError) -> Self {
      NotearamaWebError::Io(err.to_string())
  }
}

impl From<ThriftError> for NotearamaWebError {
  fn from(err: ThriftError) -> Self {
      NotearamaWebError::Io(err.to_string())
  }
}

impl From<AddrParseError> for NotearamaWebError {
  fn from(err: AddrParseError) -> Self {
      NotearamaWebError::Network(err.to_string())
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

impl From<MultipartError> for NotearamaWebError {
    fn from(err: MultipartError) -> Self {
        NotearamaWebError::Multipart(err.to_string())
    }
}