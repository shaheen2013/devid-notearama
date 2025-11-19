use actix_web::{error, HttpResponse, Result, web};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use tera::Tera;

use crate::error::NotearamaWebError;
use crate::metrics::{incr_metric_requests_total, report_metrics, incr_400_requests_total, incr_500_requests_total};

// UTILITY HANDLERS ///////////////////////////////////////////////////////////////////////////////

pub async fn metrics() -> Result<HttpResponse, NotearamaWebError> {
  Ok(HttpResponse::Ok().content_type("text/plain").body(report_metrics()))
}

pub async fn alive() -> Result<HttpResponse, NotearamaWebError> {
  Ok(HttpResponse::Ok().content_type("text/plain").body("It's alive!"))
}

pub async fn ready() -> Result<HttpResponse, NotearamaWebError> {
  Ok(HttpResponse::Ok().content_type("text/plain").body("Ready!"))
}

///////////////////////////////////////////////////////////////////////////////////////////////////


// FRONTEND HANDLERS //////////////////////////////////////////////////////////////////////////////

pub async fn index(tmpl: web::Data<Tera>) -> Result<HttpResponse, NotearamaWebError> {
  // Increment Requests counter
  incr_metric_requests_total();

  let mut ctx: tera::Context = tera::Context::new();
  ctx.insert("app", "Notearama Web");

  let page: String = match tmpl.render("index.html", &ctx) {
    Ok(r) => r,
    Err(e) => {
      // Increment the HTTP 500 counter
      incr_500_requests_total();
      return Err(e.into())
    },
  };

  Ok(HttpResponse::Ok().content_type("text/html").body(page))
}

pub async fn not_found() -> Result<HttpResponse, NotearamaWebError> {
  // Increment Requests counter
  incr_metric_requests_total();

  let file_path: &Path = Path::new("./static/html/404.html");

  match File::open(file_path) {
    Ok(mut file) => {
        let mut content: String = String::new();
        match file.read_to_string(&mut content) {
            Ok(_) => {
              // Increment the HTTP 400 counter
              incr_400_requests_total();

              return Ok(HttpResponse::NotFound()
                    .content_type("text/html")
                    .body(content))
            }
            Err(_) => {
                // Increment the HTTP 500 counter
                incr_500_requests_total();
                // Log and return an internal error if reading fails
                eprintln!("Failed to read 404.html file.");
                Err(error::ErrorInternalServerError("Internal Server Error").into())
            }
        }
    }
    Err(_) => {
        // Increment the HTTP 500 counter
        incr_500_requests_total();
        // Log and return a 500 error if file not found
        eprintln!("404.html file is missing.");
        Err(error::ErrorInternalServerError("Internal Server Error").into())
    }
  }
}

///////////////////////////////////////////////////////////////////////////////////////////////////