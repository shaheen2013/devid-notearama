use actix_web::{error, web, HttpResponse};
use std::fs::File;
use std::io::Read;
use std::path::Path;


use crate::{error::NotearamaWebError, state::AppState};


// CLIENT ERRORS 4xx //////////////////////////////////////////////////////////////////////////////

// 401
pub async fn unauthorized(state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let file_path: &Path = Path::new("./static/html/error401.html");

  match File::open(file_path) {
    Ok(mut file) => {
        let mut content: String = String::new();
        match file.read_to_string(&mut content) {
            Ok(_) => {
              // Increment the HTTP 400 counter
              state.metrics.update_http_400_total();

              return Ok(HttpResponse::Unauthorized()
                    .insert_header((
                      "Content-Security-Policy",
                      "default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';"
                    ))
                    .content_type("text/html")
                    .body(content))
            }
            Err(_) => {
                // Increment the HTTP 500 counter
                state.metrics.update_http_500_total();
                // Log and return an internal error if reading fails
                eprintln!("Failed to read error401.html file.");
                Err(error::ErrorInternalServerError("Internal Server Error").into())
            }
        }
    }
    Err(_) => {
        // Increment the HTTP 500 counter
        state.metrics.update_http_500_total();
        // Log and return a 500 error if file not found
        eprintln!("error401.html file is missing.");
        Err(error::ErrorInternalServerError("Internal Server Error").into())
    }
  }
}



// 403
pub async fn forbidden(state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let file_path: &Path = Path::new("./static/html/error403.html");

  match File::open(file_path) {
    Ok(mut file) => {
        let mut content: String = String::new();
        match file.read_to_string(&mut content) {
            Ok(_) => {
              // Increment the HTTP 400 counter
              state.metrics.update_http_400_total();

              return Ok(HttpResponse::Forbidden()
                    .insert_header((
                      "Content-Security-Policy",
                      "default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';"
                    ))
                    .content_type("text/html")
                    .body(content))
            }
            Err(_) => {
                // Increment the HTTP 500 counter
                state.metrics.update_http_500_total();
                // Log and return an internal error if reading fails
                eprintln!("Failed to read error403.html file.");
                Err(error::ErrorInternalServerError("Internal Server Error").into())
            }
        }
    }
    Err(_) => {
        // Increment the HTTP 500 counter
        state.metrics.update_http_500_total();
        // Log and return a 500 error if file not found
        eprintln!("error403.html file is missing.");
        Err(error::ErrorInternalServerError("Internal Server Error").into())
    }
  }
}


// 404
pub async fn not_found(state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let file_path: &Path = Path::new("./static/html/error404.html");

  match File::open(file_path) {
    Ok(mut file) => {
        let mut content: String = String::new();
        match file.read_to_string(&mut content) {
            Ok(_) => {
              // Increment the HTTP 400 counter
              state.metrics.update_http_400_total();

              return Ok(HttpResponse::NotFound()
                    .insert_header((
                      "Content-Security-Policy",
                      "default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';"
                    ))
                    .content_type("text/html")
                    .body(content))
            }
            Err(_) => {
                // Increment the HTTP 500 counter
                state.metrics.update_http_500_total();
                // Log and return an internal error if reading fails
                eprintln!("Failed to read 404.html file.");
                Err(error::ErrorInternalServerError("Internal Server Error").into())
            }
        }
    }
    Err(_) => {
        // Increment the HTTP 500 counter
        state.metrics.update_http_500_total();
        // Log and return a 500 error if file not found
        eprintln!("404.html file is missing.");
        Err(error::ErrorInternalServerError("Internal Server Error").into())
    }
  }
}

// 404
pub async fn no_note_link(state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let file_path: &Path = Path::new("./static/html/error404no-note-link.html");

  match File::open(file_path) {
    Ok(mut file) => {
        let mut content: String = String::new();
        match file.read_to_string(&mut content) {
            Ok(_) => {
              // Increment the HTTP 400 counter
              state.metrics.update_http_400_total();

              return Ok(HttpResponse::NotFound()
                    .content_type("text/html")
                    .body(content))
            }
            Err(_) => {
                // Increment the HTTP 500 counter
                state.metrics.update_http_500_total();
                // Log and return an internal error if reading fails
                eprintln!("Failed to read 404.html file.");
                Err(error::ErrorInternalServerError("Internal Server Error").into())
            }
        }
    }
    Err(_) => {
        // Increment the HTTP 500 counter
        state.metrics.update_http_500_total();
        // Log and return a 500 error if file not found
        eprintln!("404.html file is missing.");
        Err(error::ErrorInternalServerError("Internal Server Error").into())
    }
  }
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// SERVER ERRORS 5xx //////////////////////////////////////////////////////////////////////////////

// 500
pub async fn internal_server(state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let file_path: &Path = Path::new("./static/html/error500.html");

  match File::open(file_path) {
    Ok(mut file) => {
        let mut content: String = String::new();
        match file.read_to_string(&mut content) {
            Ok(_) => {
              // Increment the HTTP 400 counter
              state.metrics.update_http_500_total();

              return Ok(HttpResponse::InternalServerError()
                    .insert_header((
                      "Content-Security-Policy",
                      "default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';"
                    ))
                    .content_type("text/html")
                    .body(content))
            }
            Err(_) => {
                // Increment the HTTP 500 counter
                state.metrics.update_http_500_total();
                // Log and return an internal error if reading fails
                eprintln!("Failed to read error500.html file.");
                Err(error::ErrorInternalServerError("Internal Server Error").into())
            }
        }
    }
    Err(_) => {
        // Increment the HTTP 500 counter
        state.metrics.update_http_500_total();
        // Log and return a 500 error if file not found
        eprintln!("error500.html file is missing.");
        Err(error::ErrorInternalServerError("Internal Server Error").into())
    }
  }
}


///////////////////////////////////////////////////////////////////////////////////////////////////