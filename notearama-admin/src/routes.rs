use actix_web::web;


use crate::handlers::assets::{s3_file_access, serve_favicon, serve_robots};
use crate::handlers::errors::{forbidden, internal_server, no_note_link, not_found, unauthorized};
use crate::handlers::forms::{create_admin_form, create_user_form, edit_admin_form, edit_user_form, internal_links_for_submissions_and_notebooks, login, notebook_form, submission_form};
use crate::handlers::pages::{index, manage_admins, manage_notebooks, manage_submissions, manage_users, user_content};
use crate::handlers::submissions::{approve_submission, create_admin, create_user_submission, delete_admin_submission, delete_notebook_submission, delete_user_submission, edit_admin_submission, edit_user_submission, featured_update_submission, google_oauth_callback, google_oauth_start_flow, leave_review_submission, reject_submission, search_notebooks_by_title, search_users_by_email, signout, update_notebook_category};
use crate::handlers::utilities::{alive, ready, metrics};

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
  .route("/", web::get().to(index))
  .route("/favicon.ico", web::get().to(serve_favicon))
  .route("/robots.txt", web::get().to(serve_robots))
  .route("/login", web::get().to(login))
  .route("/signout", web::post().to(signout))

  //.route("/admins/{id}", )
  .route("/admins/create", web::get().to(create_admin_form))
  .route("/admins/create", web::post().to(create_admin))
  .route("/admins/profile/{id}", web::get().to(edit_admin_form))
  .route("/admins/edit/{id}", web::put().to(edit_admin_submission))
  .route("/admins/delete/{id}", web::post().to(delete_admin_submission))

  .route("/users/create", web::get().to(create_user_form))
  .route("/users/create", web::post().to(create_user_submission))
  .route("/users/search", web::get().to(search_users_by_email))
  .route("/users/profile/{uuid}", web::get().to(edit_user_form))
  .route("/users/delete/{uuid}", web::post().to(delete_user_submission))
  .route("/users/edit/{uuid}", web::post().to(edit_user_submission))
  

  .route("/edit-content/{username}/notebook/{notebook_id}/note/{note_id}", web::get().to(notebook_form))
  .route("/content/{uuid}", web::get().to(user_content))
  .route("/internal-links/notebook/{notebook_id}/note/{note_id}", web::get().to(internal_links_for_submissions_and_notebooks))
  .route("/edit-featured/{uuid}", web::patch().to(featured_update_submission))
  .route("/notebook/delete/{uuid}", web::delete().to(delete_notebook_submission))
  .route("/notebook/category/{uuid}", web::patch().to(update_notebook_category))
  .route("/notebooks/search", web::get().to(search_notebooks_by_title))




  .route("/submissions/review/{id}", web::get().to(submission_form))
  .route("/submissions/review/unload/{uuid}", web::post().to(leave_review_submission))
  .route("/submissions/reject/{uuid}", web::delete().to(reject_submission))
  .route("/submissions/approve/{uuid}", web::post().to(approve_submission))

  .route("/manage-admins", web::get().to(manage_admins))
  .route("/manage-users", web::get().to(manage_users))
  .route("/manage-submissions", web::get().to(manage_submissions))
  .route("/manage-notebooks", web::get().to(manage_notebooks))

  .route("/note-content/{filename}", web::get().to(s3_file_access))

  .default_service(web::to(not_found));
}

///////////////////////////////////////////////////////////////////////////////////////////////////


// API ROUTES /////////////////////////////////////////////////////////////////////////////////////

// pub fn api_routes(cfg: &mut web::ServiceConfig) {
//   cfg.service(web::scope("/api")
//   // .route()
//   )
// }

///////////////////////////////////////////////////////////////////////////////////////////////////


// OAUTH ROUTES ///////////////////////////////////////////////////////////////////////////////////


pub fn oauth_routes(cfg: &mut web::ServiceConfig) {
  cfg.service(web::scope("/oauth")
    .route("/google/start", web::get().to(google_oauth_start_flow))
    .route("/google", web::get().to(google_oauth_callback))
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