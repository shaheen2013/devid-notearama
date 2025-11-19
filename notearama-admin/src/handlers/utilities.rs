use actix_web::{HttpResponse, Result, web, http::header::ContentType};


use crate::error::NotearamaWebError;
use crate::state::AppState;



// CLUSTER UTILITY HANDLERS ///////////////////////////////////////////////////////////////////////

pub async fn metrics(state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  Ok(HttpResponse::Ok().content_type(ContentType::plaintext()).body(state.metrics.report_metrics()))
}

pub async fn alive() -> Result<HttpResponse, NotearamaWebError> {
  Ok(HttpResponse::Ok().content_type(ContentType::plaintext()).body("It's alive!"))
}

pub async fn ready() -> Result<HttpResponse, NotearamaWebError> {
  Ok(HttpResponse::Ok().content_type(ContentType::plaintext()).body("Ready!"))
}

///////////////////////////////////////////////////////////////////////////////////////////////////