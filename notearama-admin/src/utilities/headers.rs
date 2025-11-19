use actix_web::error::Error;
use actix_web::dev::ServiceRequest;
use actix_web::HttpRequest;

use crate::error::NotearamaWebError;


pub fn extract_svc_header(header: &str, req: &ServiceRequest) -> Result<String, Error> {
  let header_value: &str = match req.headers().get(header) {
    Some(val) => {
      val.to_str().map_err(|e| NotearamaWebError::ActixServer(format!("{}", e)))?
    },
    None => {
      return Err(NotearamaWebError::ActixServer(format!("A {} was not found.", header)).into())
    },
  };

  Ok(header_value.to_string())
}

pub fn extract_http_header(header: &str, req: &HttpRequest) -> Result<String, Error> {
  let header_value: &str = match req.headers().get(header) {
    Some(val) => {
      val.to_str().map_err(|e| NotearamaWebError::ActixServer(format!("{}", e)))?
    },
    None => {
      return Err(NotearamaWebError::ActixServer(format!("A {} was not found.", header)).into())
    },
  };

  Ok(header_value.to_string())
}
