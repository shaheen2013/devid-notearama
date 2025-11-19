use actix_web::{error, HttpResponse, Result, web, http::header};
use aws_sdk_s3::operation::get_object::GetObjectOutput;
use bytes::Bytes;
use std::path::Path;


use crate::db::query::get_sitemap_by_username;
use crate::error::NotearamaWebError;
use crate::handlers::errors::not_found;
use crate::state::AppState;
use crate::utilities::aws_s3::S3Client;


// STATIC ASSETS HANDLERS /////////////////////////////////////////////////////////////////////////

pub async fn serve_favicon(state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let file_path: &Path = Path::new("./static/icons/favicon.ico");

  match std::fs::read(file_path) {
    Ok(file) => {
        return Ok(HttpResponse::Ok()
              .content_type("image/x-icon")
              .body(file));
    }
    Err(_) => {
        // Increment the HTTP 500 counter
        state.metrics.update_http_500_total();
        // Log and return a 500 error if file not found
        eprintln!("favicon.ico file is missing.");
        Err(error::ErrorInternalServerError("Internal Server Error").into())
    }
  }
}

pub async fn serve_robots(state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let file_path: &Path = Path::new("./static/special/robots.txt");

  match std::fs::read(file_path) {
    Ok(file) => {
        return Ok(HttpResponse::Ok()
              .content_type("text/plain")
              .body(file));
    }
    Err(_) => {
        // Increment the HTTP 500 counter
        state.metrics.update_http_500_total();
        // Log and return a 500 error if file not found
        eprintln!("robots.txt file is missing.");
        Err(error::ErrorInternalServerError("Internal Server Error").into())
    }
  }
}

pub async fn s3_file_access(filename: web::Path<String>, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let s3: &S3Client = &state.aws_s3;

  let resp: GetObjectOutput = s3.get_file(&filename).await?;

  let bytes: Bytes = resp.body.collect().await?.into_bytes();

  Ok(HttpResponse::Ok()
      .insert_header((
          header::CONTENT_TYPE,
          mime_guess::from_path(&(*filename))
              .first_or_octet_stream()
              .to_string(),
      ))
      .insert_header((header::CACHE_CONTROL, "max-age=31536000"))
      .insert_header((
          header::CONTENT_DISPOSITION,
          format!("inline; filename=\"{}\"", filename),
      ))
      .body(bytes)
  )
}


pub async fn serve_sitemaps(filename: web::Path<String>, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let username: String = filename.into_inner();
  let sitemap_name: String = format!("{}.xml", &username);

  if &sitemap_name == "curated.xml" {
    let file_path: &Path = Path::new("./static/xml/curated.xml");

    match std::fs::read(file_path) {
      Ok(file) => {
          return Ok(HttpResponse::Ok()
                .content_type("application/xml")
                .body(file));
      }
      Err(_) => {
          // Increment the HTTP 500 counter
          state.metrics.update_http_500_total();
          // Log and return a 500 error if file not found
          eprintln!("robots.txt file is missing.");
          return Err(error::ErrorInternalServerError("Internal Server Error").into())
      }
    }
  } else {
    // These sitemaps will be by username.
    match get_sitemap_by_username(&state.pg_pool, &username).await? {
      Some(sitemap) => {
        return Ok(HttpResponse::Ok()
            .content_type("application/xml")
            .body(sitemap))
      },
      None => {
        return Ok(not_found(state).await?);
      },
    }
  }
}



///////////////////////////////////////////////////////////////////////////////////////////////////

