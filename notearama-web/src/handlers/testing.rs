use actix_web::{web, HttpRequest, HttpResponse, Result};


use crate::error::NotearamaWebError;
use crate::middleware::cookies::extract_http_cookie_val;
use crate::state::AppState;


// CODEBLOCK //////////////////////////////////////////////////////////////////////////////////////

pub async fn codeblock(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let _sid: String = extract_http_cookie_val("sidarama", &req);

  let ctx: tera::Context = tera::Context::new();

  let page: String = match state.tera.render("evernote.html", &ctx) {
    Ok(r) => r,
    Err(e) => {
      // Increment the HTTP 500 counter
      state.metrics.update_http_500_total();
      return Err(e.into())
    },
  };

  Ok(HttpResponse::Ok()
    .insert_header((
      "Content-Security-Policy",
      "default-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self';"
    ))
    .content_type("text/html")
    .body(page))
}

///////////////////////////////////////////////////////////////////////////////////////////////////


///////////////////////////////////////////////////////////////////////////////////////////////////

// pub async fn email_reset_link(state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
//   let mut ctx: tera::Context = tera::Context::new();
//   let reset_url = format!("/password-reset?t={}", generate_random_base64url_safe_string(64));
//   ctx.insert("reset_url", &reset_url);

//   let page: String = match state.tera.render("email-link.html", &ctx) {
//     Ok(r) => r,
//     Err(e) => {
//       // Increment the HTTP 500 counter
//       state.metrics.update_http_500_total();
//       return Err(e.into())
//     },
//   };

//   Ok(HttpResponse::Ok()
//     .insert_header((
//       "Content-Security-Policy",
//       "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; font-src 'self' https://fonts.googleapis.com https://fonts.gstatic.com; img-src 'self' img.mailinblue.com;"
//     ))
//     .content_type("text/html")
//     .body(page))
// }

///////////////////////////////////////////////////////////////////////////////////////////////////