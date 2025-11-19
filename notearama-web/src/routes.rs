use actix_web::web;


use crate::handlers::assets::{s3_file_access, serve_favicon, serve_robots};
use crate::handlers::enex::{upload_enex_file, get_enex_imports, get_enex_processing_progress};
use crate::handlers::forms::profile;
use crate::handlers::pages::{my_collections, my_notebooks, my_submissions, notebook_api, notebook_view, single_category, increment_notebook_view_api, increment_note_view_api, rate_notebook_api, rate_note_api, clear_notebook_rating_api, clear_note_rating_api, get_notebook_user_rating_api, get_notes_user_ratings_api, most_read, highest_rated};
use crate::handlers::submissions::{evernote_submit_notebooks, profile_submission};
use crate::handlers::testing::codeblock;
use crate::handlers::utility::{alive, metrics, ready};
use crate::handlers::errors::{forbidden, internal_server, no_note_link, unauthorized};

use crate::handlers::submissions::{send_email_verification_link, verify_email, pass_reset_email_request_submission, reset_pass_submission, login_submit, google_oauth_callback, google_oauth_start_flow, evernote_oauth_callback, evernote_oauth_start_flow, signout, signup_submit};
use crate::handlers::pages::{email_verification_confirmation_page, pass_reset_confirmation_page, pass_reset_email_confirmation_page, categories, featured, index, new, popular};
use crate::handlers::forms::{forgot_pass_form, reset_pass_form, login, signup_form};
use crate::handlers::errors::not_found;


// UTILITY ROUTES /////////////////////////////////////////////////////////////////////////////////

pub fn utility_routes(cfg: &mut web::ServiceConfig) {
  cfg
    .route("/alive", web::get().to(alive))
    .route("/ready", web::get().to(ready))
    .route("/metrics", web::get().to(metrics));
}

///////////////////////////////////////////////////////////////////////////////////////////////////


// FRONTEND ROUTES ////////////////////////////////////////////////////////////////////////////////


pub fn frontend_routes(cfg: &mut web::ServiceConfig) {
  cfg
  .route("/{username}/notebook/{notebook_id}/note/{note_id}", web::get().to(notebook_view))

  .route("/password-reset", web::get().to(reset_pass_form))
  .route("/reset-pass-submission", web::patch().to(reset_pass_submission))
  .route("/reset-pass-succeeded", web::get().to(pass_reset_confirmation_page))
  .route("/send-email-verification", web::post().to(send_email_verification_link))
  .route("/email-verify", web::get().to(verify_email))
  .route("/email-verified", web::get().to(email_verification_confirmation_page))
  
  .route("/signup", web::get().to(signup_form))
  .route("/signup", web::post().to(signup_submit))
  .route("/signout", web::post().to(signout))
  .route("/login", web::get().to(login))
  .route("/login", web::post().to(login_submit))

  .route("/categories/{name}", web::get().to(single_category))
  .route("/categories", web::get().to(categories))
  
  .route("/featured", web::get().to(featured))
  .route("/most-read", web::get().to(most_read))
  .route("/highest-rated", web::get().to(highest_rated))
  .route("/new", web::get().to(new))
  .route("/popular", web::get().to(popular))
  .route("/profile", web::get().to(profile))
  .route("/favicon.ico", web::get().to(serve_favicon))
  .route("/robots.txt", web::get().to(serve_robots))


  .route("/forgot-pass", web::get().to(forgot_pass_form))
  .route("/reset-sent", web::get().to(pass_reset_email_confirmation_page))

  .route("/profile", web::put().to(profile_submission))
  .route("/submissions", web::get().to(my_submissions))
  .route("/my-collections", web::get().to(my_collections))
  .route("/my-notebooks", web::get().to(my_notebooks))

  .route("/send-reset", web::post().to(pass_reset_email_request_submission))
  .route("/style-sent", web::get().to(pass_reset_email_confirmation_page))

  .route("/evernote-styles", web::get().to(codeblock))

  .route("/note-content/{filename}", web::get().to(s3_file_access))
  .route("/api/notebook/{notebook_id}", web::get().to(notebook_api))
  .route("/api/notebook/{notebook_id}/view", web::post().to(increment_notebook_view_api))
  .route("/api/note/{note_id}/view", web::post().to(increment_note_view_api))
  .route("/api/notebook/{notebook_id}/rate", web::post().to(rate_notebook_api))
  .route("/api/note/{note_id}/rate", web::post().to(rate_note_api))
  .route("/api/notebook/{notebook_id}/rate", web::delete().to(clear_notebook_rating_api))
  .route("/api/note/{note_id}/rate", web::delete().to(clear_note_rating_api))
  .route("/api/notebook/{notebook_id}/user-rating", web::get().to(get_notebook_user_rating_api))
  .route("/api/notes/user-ratings", web::post().to(get_notes_user_ratings_api))



  .route("/", web::get().to(index))
  .default_service(web::to(not_found));
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// API ROUTES /////////////////////////////////////////////////////////////////////////////////////


pub fn evernote_routes(cfg: &mut web::ServiceConfig) {
  cfg.service(web::scope("/evernote")
    .route("/submissions", web::post().to(evernote_submit_notebooks))
  );
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// ENEX ROUTES ////////////////////////////////////////////////////////////////////////////////////


pub fn enex_routes(cfg: &mut web::ServiceConfig) {
  cfg.service(web::scope("/enex")
    .route("/upload", web::post().to(upload_enex_file))
    .route("/imports", web::get().to(get_enex_imports))
    .route("/progress/{import_id}", web::get().to(get_enex_processing_progress))
  );
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// OAUTH ROUTES ///////////////////////////////////////////////////////////////////////////////////


pub fn oauth_routes(cfg: &mut web::ServiceConfig) {
  cfg.service(web::scope("/oauth")
    .route("/google/start", web::get().to(google_oauth_start_flow))
    .route("/google", web::get().to(google_oauth_callback))
    .route("/evernote/start", web::get().to(evernote_oauth_start_flow))
    .route("/evernote", web::get().to(evernote_oauth_callback))
  );
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// ERROR ROUTES ///////////////////////////////////////////////////////////////////////////////////


pub fn error_routes(cfg: &mut web::ServiceConfig) {
  cfg.service(web::scope("/errors")
    .route("/500", web::get().to(internal_server))
    .route("/401", web::get().to(unauthorized))
    .route("/403", web::get().to(forbidden))
    .route("/404", web::get().to(not_found))
    .route("/no-note", web::get().to(no_note_link))
  );
}


///////////////////////////////////////////////////////////////////////////////////////////////////