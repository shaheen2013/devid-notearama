
use std::collections::HashSet;

use actix_web::{cookie::{Cookie, SameSite}, web, HttpRequest, HttpResponse};
use bytes::Bytes;
use redis::aio::MultiplexedConnection;
use redis::AsyncCommands;
use tera::Context;
use uuid::{Uuid};

use crate::{data::{AdminSession, FetchApiRedirect, NoteId, SubmissionsBeingReviewed, COUNTRIES, COUNTRY_STATES}, db::{model::{Admin, NotearamaNote, NotebookWithNotes, SubmissionWithNotes, SubmittedNote, User}, query::{get_admin_by_id, get_notebook_and_notes_by_notebook_id, get_submission_and_notes_by_submission_id, get_user_by_id, get_user_by_username}}, error::NotearamaWebError, handlers::errors::{no_note_link}, middleware::cookies::extract_http_cookie_val, state::AppState, utilities::{auth::is_client_fetch, redis_utils::{get_session, get_submissions_tracker}}};

use crate::data::CATEGORIES;

// SESSION ////////////////////////////////////////////////////////////////////////////////////////


pub async fn login(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session.
  let sid: String = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  let ctx: tera::Context = tera::Context::new();
  let page: String = match state.tera.render("login.html", &ctx) {
    Ok(r) => r,
    Err(e) => {
      // Increment the HTTP 500 counter
      state.metrics.update_http_500_total();
      return Err(e.into())
    },
  };

  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/login");
  cookie.set_same_site(SameSite::Strict);

  Ok(HttpResponse::Ok()
    .cookie(cookie)
    .insert_header((
      "Content-Security-Policy",
      format!("default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';")
    ))
    .content_type("text/html")
    .body(page))
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// ADMINS /////////////////////////////////////////////////////////////////////////////////////////


pub async fn create_admin_form(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get session.
  let sid: String = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  let is_fetch: bool = is_client_fetch(&req);

  if session.id == Uuid::nil() {
    state.metrics.update_http_400_total();
    if is_fetch {
      let redirect: FetchApiRedirect = FetchApiRedirect { location: "/errors/401".to_string() };
      return Ok(
        HttpResponse::Unauthorized()
        .json(&redirect)
      );
    } else {
      return Ok(
        HttpResponse::Found()
        .append_header(("Location", "/errors/401"))
        .finish()
      );
    }
  }

  let admin: Admin = get_admin_by_id(&state.pg_pool, session.id).await?;

  let is_super: bool = admin.is_super_admin();

  // 403
  if !is_super {
    state.metrics.update_http_400_total();
    if is_fetch {
      let redirect: FetchApiRedirect = FetchApiRedirect { location: "/errors/403".to_string() };
      return Ok(
        HttpResponse::Unauthorized()
        .json(&redirect)
      );
    } else {
      return Ok(
        HttpResponse::Found()
        .append_header(("Location", "/errors/403"))
        .finish()
      );
    }
  }

  let display_name: String = admin.get_display_name();

  let user_initial = match admin.capitalize_first_char() {
    Some(c) => c,
    // 500 Page
    None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
  };

  let countries = COUNTRIES.as_ref();

  let mut ctx: tera::Context = tera::Context::new();
  ctx.insert("is_super", &admin.is_super_admin());
  ctx.insert("display_name", &display_name);
  ctx.insert("user_initial", &user_initial);
  ctx.insert("countries", &countries);
  ctx.insert("my_id", &session.id);


  let page: String = match state.tera.render("create-admin-form.html", &ctx) {
    Ok(r) => r,
    Err(e) => {
      // Increment the HTTP 500 counter
      state.metrics.update_http_500_total();
      return Err(e.into())
    },
  };

  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/admins/create");
  cookie.set_same_site(SameSite::Strict);

  Ok(HttpResponse::Ok()
    .cookie(cookie)
    .insert_header((
      "Content-Security-Policy",
      format!("default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';")
    ))
    .content_type("text/html")
    .body(page))
}


pub async fn edit_admin_form(path_id: web::Path<Uuid>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get session.
  let sid: String = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  let is_fetch: bool = is_client_fetch(&req);

  if session.id == Uuid::nil() {
    state.metrics.update_http_400_total();
    if is_fetch {
      let redirect: FetchApiRedirect = FetchApiRedirect { location: "/errors/401".to_string() };
      return Ok(
        HttpResponse::Unauthorized()
        .json(&redirect)
      );
    } else {
      return Ok(
        HttpResponse::Found()
        .append_header(("Location", "/errors/401"))
        .finish()
      );
    }
  }

  // Logged in admin.
  let admin: Admin = get_admin_by_id(&state.pg_pool, session.id).await?;
  let is_super: bool = admin.is_super_admin();
  let is_david_nagy: bool = admin.email == Some("dave@notearama.com".to_string());

  // Admin who's profile is being accessed.
  let admin_id: Uuid = path_id.into_inner();
  let admin_to_edit: Admin = get_admin_by_id(&state.pg_pool, admin_id).await?;
  let target_is_super = admin_to_edit.is_super_admin();

  let is_me: bool = admin.id == admin_to_edit.id;


  let display_name: String = admin.get_display_name();

  let user_initial = match admin.capitalize_first_char() {
    Some(c) => c,
    // 500 Page
    None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
  };

  // Countries vector for selecct menu
  let countries = COUNTRIES.as_ref();

  // Get admin state.
  let states_by_country = COUNTRY_STATES.as_ref();
  let admin_country = admin_to_edit.get_country()?;

  // Obtain state values for the selected country.
  let states = match states_by_country.get(admin_country) {
    Some(v) => v.states.clone(),
    None => Vec::new(),
  };

  let mut ctx: tera::Context = tera::Context::new();
  ctx.insert("display_name", &display_name);
  ctx.insert("user_initial", &user_initial);
  ctx.insert("countries", &countries);
  ctx.insert("states", &states);
  ctx.insert("is_super", &is_super);
  ctx.insert("target_is_super", &target_is_super);
  ctx.insert("is_david_nagy", &is_david_nagy);
  ctx.insert("is_me", &is_me);
  ctx.insert("admin", &admin_to_edit);
  ctx.insert("my_id", &session.id);

  ctx.insert("role", &admin_to_edit.get_role_string());

  let page: String = match state.tera.render("edit-admin-form.html", &ctx) {
    Ok(r) => r,
    Err(e) => {
      // Increment the HTTP 500 counter
      state.metrics.update_http_500_total();
      return Err(e.into())
    },
  };

  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/admins/profile");
  cookie.set_same_site(SameSite::Strict);

  Ok(HttpResponse::Ok()
    .cookie(cookie)
    .insert_header((
      "Content-Security-Policy",
      format!("default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';")
    ))
    .content_type("text/html")
    .body(page))
}




///////////////////////////////////////////////////////////////////////////////////////////////////


// NOTEBOOKS //////////////////////////////////////////////////////////////////////////////////////

// "/{username}/notebook/{notebook_id}/note/{note_id}"
pub async fn notebook_form(path: web::Path<(String, Uuid, Uuid)>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get session.
  let sid: String = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  let is_fetch: bool = is_client_fetch(&req);

  if session.id == Uuid::nil() {
    state.metrics.update_http_400_total();
    if is_fetch {
      let redirect: FetchApiRedirect = FetchApiRedirect { location: "/errors/401".to_string() };
      return Ok(
        HttpResponse::Unauthorized()
        .json(&redirect)
      );
    } else {
      return Ok(
        HttpResponse::Found()
        .append_header(("Location", "/errors/401"))
        .finish()
      );
    }
  }

  let admin: Admin = get_admin_by_id(&state.pg_pool, session.id).await?;
  let is_super: bool = admin.is_super_admin();
  let display_name: String = admin.get_display_name();

  let user_initial = match admin.capitalize_first_char() {
    Some(c) => c,
    // 500 Page
    None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
  };


  let (username, notebook_id, note_id) = path.into_inner();

  let publisher: User = get_user_by_username(&state.pg_pool, &username).await?;

  let notebook_with_notes: NotebookWithNotes = get_notebook_and_notes_by_notebook_id(&state.pg_pool, &notebook_id).await?;

  let mut ctx = tera::Context::new();

  let mut note_to_render: Option<NotearamaNote> = None;
  for note in &notebook_with_notes.notes {
    if note.id == Some(note_id) {
      note_to_render = Some(note.clone());
    }
  }

  if let None = note_to_render {
    note_to_render = Some(notebook_with_notes.notes[0].clone());
  }

  ctx.insert("display_name", &display_name);
  ctx.insert("user_initial", &user_initial);
  ctx.insert("my_id", &admin.id);
  ctx.insert("is_super", &is_super);
  ctx.insert("publisher", &publisher);
  ctx.insert("notebook", &notebook_with_notes.notebook);
  ctx.insert("note_to_render", &note_to_render);
  ctx.insert("notes", &notebook_with_notes.notes);
  ctx.insert("categories", &CATEGORIES);
  ctx.insert("current_category", notebook_with_notes.notebook.get_category_str_ref());


  let page: String = match state.tera.render("edit-notebook.html", &ctx) {
    Ok(r) => r,
    Err(e) => {
      // Increment the HTTP 500 counter
      state.metrics.update_http_500_total();
      return Err(e.into())
    },
  };


  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/edit-content/");
  cookie.set_same_site(SameSite::Strict);


  Ok(HttpResponse::Ok()
    .cookie(cookie)
    .insert_header((
      "Content-Security-Policy",
      format!("default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';")
    ))
    .content_type("text/html")
    .body(page))
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// SUBMISSIONS ////////////////////////////////////////////////////////////////////////////////////


pub async fn submission_form(id: web::Path<Uuid>, note: web::Query<NoteId>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid: String = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  let is_fetch: bool = is_client_fetch(&req);

  if session.id == Uuid::nil() {
    state.metrics.update_http_400_total();
    if is_fetch {
      let redirect: FetchApiRedirect = FetchApiRedirect { location: "/errors/401".to_string() };
      return Ok(
        HttpResponse::Unauthorized()
        .json(&redirect)
      );
    } else {
      return Ok(
        HttpResponse::Found()
        .append_header(("Location", "/errors/401"))
        .finish()
      );
    }
  }

  let admin: Admin = get_admin_by_id(&state.pg_pool, session.id).await?;
  let my_id: Uuid = admin.get_id()?;
  let is_super: bool = admin.is_super_admin();

  let display_name: String = admin.get_display_name();
  let user_initial = match admin.capitalize_first_char() {
    Some(c) => c,
    // 500 Page
    None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
  };

  let submission_uuid: Uuid = id.into_inner();

  // Get submission and notes.
  let submission_with_notes: SubmissionWithNotes = get_submission_and_notes_by_submission_id(&state.pg_pool, &submission_uuid).await?;

  // Query for user who submitted notebook.
  let user_id: Uuid = submission_with_notes.submission.user_id;

  let publisher: User = get_user_by_id(&state.pg_pool, &user_id).await?;

  let mut submission_tracker: SubmissionsBeingReviewed = get_submissions_tracker(&mut valkey_conn).await?;


  let uuid_string: String = submission_uuid.to_string();
  let admin_id: Uuid = admin.id.unwrap();
  match submission_tracker.map.get_mut(&uuid_string) {
    Some(admins) => {
      admins.insert(admin_id);
    },
    None => {
      let mut new_review: HashSet<Uuid> = HashSet::new();
      new_review.insert(admin_id);
      submission_tracker.map.insert(uuid_string, new_review);
    },
  }

  let json_tracker: String = serde_json::to_string(&submission_tracker)?;
  let tracker_bytes: &[u8] = &Bytes::from(json_tracker);
  let _:() = valkey_conn.set_ex("admin_submissions_tracker", tracker_bytes, 3600).await?; 

  println!("TRACKER IN REVIEW: {:?}", submission_tracker);

  let note_id_to_render: Option<Uuid> = match note.into_inner().id {
    Some(to) => Some(to),
    None => {
      if let Some(first_note) = submission_with_notes.notes.first() {
        if let Some(id) = first_note.id {
          Some(id.clone())
        } else {
          return Err(NotearamaWebError::ActixServer("No valid default note.".to_string()));
        }
      } else {
          return Err(NotearamaWebError::ActixServer("No valid default note.".to_string()));
      }
    },
  };

  let mut note_to_render: Option<SubmittedNote> = None;
  for note in &submission_with_notes.notes {
    if note.id == note_id_to_render {
      note_to_render = Some(note.clone());
    }
  }

  let notes_to_display: Vec<SubmittedNote> = submission_with_notes.notes
    .into_iter()
    .filter(|note| note.id != Some(Uuid::nil()))
    .collect();

  // println!("CONTENT: {}", note_to_render.content);

  let mut ctx = tera::Context::new();
  ctx.insert("display_name", &display_name);
  ctx.insert("user_initial", &user_initial);
  ctx.insert("my_id", &my_id);
  ctx.insert("is_super", &is_super);
  ctx.insert("publisher", &publisher);
  ctx.insert("notebook", &submission_with_notes.submission);
  ctx.insert("notes", &notes_to_display);
  ctx.insert("note_to_render", &note_to_render);
  ctx.insert("categories", &CATEGORIES);

  let page: String = match state.tera.render("review-submission.html", &ctx) {
    Ok(r) => r,
    Err(e) => {
      // Increment the HTTP 500 counter
      state.metrics.update_http_500_total();
      return Err(e.into())
    },
  };


  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/submissions/review");
  cookie.set_same_site(SameSite::Strict);


  Ok(HttpResponse::Ok()
    .cookie(cookie)
    .insert_header((
      "Content-Security-Policy",
      format!("default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';")
    ))
    .content_type("text/html")
    .body(page))
}



pub async fn internal_links_for_submissions_and_notebooks(id: web::Path<(Uuid, Uuid)>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid: String = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  let is_fetch: bool = is_client_fetch(&req);

  if session.id == Uuid::nil() {
    state.metrics.update_http_400_total();
    if is_fetch {
      let redirect: FetchApiRedirect = FetchApiRedirect { location: "/errors/401".to_string() };
      return Ok(
        HttpResponse::Unauthorized()
        .json(&redirect)
      );
    } else {
      return Ok(
        HttpResponse::Found()
        .append_header(("Location", "/errors/401"))
        .finish()
      );
    }
  }

  let admin: Admin = get_admin_by_id(&state.pg_pool, session.id).await?;
  let my_id: Uuid = admin.get_id()?;
  let is_super: bool = admin.is_super_admin();

  let display_name: String = admin.get_display_name();
  let user_initial = match admin.capitalize_first_char() {
    Some(c) => c,
    // 500 Page
    None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
  };

  let (notebook_id, note_id) = id.into_inner();


  // Try submissions first
  match get_submission_and_notes_by_submission_id(&state.pg_pool, &notebook_id).await {
    Ok(submission_with_notes) => {
      // Query for user who submitted notebook.
      let user_id: Uuid = submission_with_notes.submission.user_id;

      let publisher: User = get_user_by_id(&state.pg_pool, &user_id).await?;

      let mut submission_tracker: SubmissionsBeingReviewed = get_submissions_tracker(&mut valkey_conn).await?;

      let uuid_string: String = notebook_id.to_string();
      let admin_id: Uuid = admin.id.unwrap();
      match submission_tracker.map.get_mut(&uuid_string) {
        Some(admins) => {
          admins.insert(admin_id);
        },
        None => {
          let mut new_review: HashSet<Uuid> = HashSet::new();
          new_review.insert(admin_id);
          submission_tracker.map.insert(uuid_string, new_review);
        },
      }

      let json_tracker: String = serde_json::to_string(&submission_tracker)?;
      let tracker_bytes: &[u8] = &Bytes::from(json_tracker);
      let _:() = valkey_conn.set_ex("admin_submissions_tracker", tracker_bytes, 3600).await?; 

      println!("TRACKER IN REVIEW: {:?}", submission_tracker);

      let mut note_to_render: Option<SubmittedNote> = None;
      for note in &submission_with_notes.notes {
        if note.id == Some(note_id) {
          note_to_render = Some(note.clone());
        }
      }

      if let None = note_to_render {
        note_to_render = Some(submission_with_notes.notes[0].clone());
      }

      // println!("CONTENT: {}", note_to_render.content);

      let mut ctx = tera::Context::new();
      ctx.insert("display_name", &display_name);
      ctx.insert("user_initial", &user_initial);
      ctx.insert("my_id", &my_id);
      ctx.insert("is_super", &is_super);
      ctx.insert("publisher", &publisher);
      ctx.insert("notebook", &submission_with_notes.submission);
      ctx.insert("notes", &submission_with_notes.notes);
      ctx.insert("note_to_render", &note_to_render);
      ctx.insert("categories", &CATEGORIES);

      let page: String = match state.tera.render("internal-note-links-submission.html", &ctx) {
        Ok(r) => r,
        Err(e) => {
          // Increment the HTTP 500 counter
          state.metrics.update_http_500_total();
          return Err(e.into())
        },
      };


      let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
      cookie.set_path("/internal-links/notebook/");
      cookie.set_same_site(SameSite::Strict);


      return Ok(HttpResponse::Ok()
        .cookie(cookie)
        .insert_header((
          "Content-Security-Policy",
          format!("default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';")
        ))
        .content_type("text/html")
        .body(page))
    },
    Err(_) => {
      match get_notebook_and_notes_by_notebook_id(&state.pg_pool, &notebook_id).await {
        Ok(notebook_with_notes) => {
          // Query for user who submitted notebook.
          let user_id = match &notebook_with_notes.notebook.user_id {
            Some(u) => u.clone(),
            None => {
              return Err(NotearamaWebError::ActixServer("Notebook does not have a valid user_id.".to_string()));
            },
          };

          let publisher: User = get_user_by_id(&state.pg_pool, &user_id).await?;

          let mut note_to_render: Option<NotearamaNote> = None;
          for note in &notebook_with_notes.notes {
            if note.id == Some(note_id) {
              note_to_render = Some(note.clone());
            }
          }

          if let None = note_to_render {
            note_to_render = Some(notebook_with_notes.notes[0].clone());
          }

          // println!("CONTENT: {}", note_to_render.content);

          let mut ctx = tera::Context::new();
          ctx.insert("display_name", &display_name);
          ctx.insert("user_initial", &user_initial);
          ctx.insert("my_id", &my_id);
          ctx.insert("is_super", &is_super);
          ctx.insert("publisher", &publisher);
          ctx.insert("notebook", &notebook_with_notes.notebook);
          ctx.insert("notes", &notebook_with_notes.notes);
          ctx.insert("note_to_render", &note_to_render);
          ctx.insert("categories", &CATEGORIES);

          let page: String = match state.tera.render("internal-note-links-notebook.html", &ctx) {
            Ok(r) => r,
            Err(e) => {
              // Increment the HTTP 500 counter
              state.metrics.update_http_500_total();
              return Err(e.into())
            },
          };

          let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
          cookie.set_path("/internal-links/notebook/");
          cookie.set_same_site(SameSite::Strict);


          return Ok(HttpResponse::Ok()
            .cookie(cookie)
            .insert_header((
              "Content-Security-Policy",
              format!("default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';")
            ))
            .content_type("text/html")
            .body(page))
        },
        Err(_) => {
          return Ok(no_note_link(state).await?)
        },
      }
    },
  }
}
  

///////////////////////////////////////////////////////////////////////////////////////////////////


// USERS //////////////////////////////////////////////////////////////////////////////////////////


pub async fn create_user_form(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  let is_fetch: bool = is_client_fetch(&req);

  if session.id == Uuid::nil() {
    state.metrics.update_http_400_total();
    if is_fetch {
      let redirect: FetchApiRedirect = FetchApiRedirect { location: "/errors/401".to_string() };
      return Ok(
        HttpResponse::Unauthorized()
        .json(&redirect)
      );
    } else {
      return Ok(
        HttpResponse::Found()
        .append_header(("Location", "/errors/401"))
        .finish()
      );
    }
  }

  let admin: Admin = get_admin_by_id(&state.pg_pool, session.id).await?;

  let is_super: bool = admin.is_super_admin();

  let display_name: String = admin.get_display_name();

  let user_initial = match admin.capitalize_first_char() {
    Some(c) => c,
    // 500 Page
    None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
  };

  let countries = COUNTRIES.as_ref();

  let mut ctx: tera::Context = tera::Context::new();
  ctx.insert("display_name", &display_name);
  ctx.insert("user_initial", &user_initial);
  ctx.insert("countries", &countries);
  ctx.insert("my_id", &session.id);
  ctx.insert("is_super", &is_super);


  let page: String = match state.tera.render("create-user-form.html", &ctx) {
    Ok(r) => r,
    Err(e) => {
      // Increment the HTTP 500 counter
      state.metrics.update_http_500_total();
      return Err(e.into())
    },
  };

  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/users/create");
  cookie.set_same_site(SameSite::Strict);

  Ok(HttpResponse::Ok()
    .cookie(cookie)
    .insert_header((
      "Content-Security-Policy",
      format!("default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';")
    ))
    .content_type("text/html")
    .body(page))

}


pub async fn edit_user_form(uuid: web::Path<Uuid>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  // Sent by browser or javascript?
  let is_fetch: bool = is_client_fetch(&req);

  if session.id == Uuid::nil() {
    state.metrics.update_http_400_total();
    if is_fetch {
      let redirect: FetchApiRedirect = FetchApiRedirect { location: "/errors/401".to_string() };
      return Ok(
        HttpResponse::Unauthorized()
        .json(&redirect)
      );
    } else {
      return Ok(
        HttpResponse::Found()
        .append_header(("Location", "/errors/401"))
        .finish()
      );
    }
  }

  let admin: Admin = get_admin_by_id(&state.pg_pool, session.id).await?;

  let is_super: bool = admin.is_super_admin();

  let display_name: String = admin.get_display_name();

  let user_initial = match admin.capitalize_first_char() {
    Some(c) => c,
    // 500 Page
    None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
  };

  let user_to_edit_id: Uuid = uuid.into_inner();

  let user_to_edit: User = get_user_by_id(&state.pg_pool, &user_to_edit_id).await?;

  let user_email = match &user_to_edit.email {
    Some(em) => em.clone(),
    None => "".to_string(),
  };

  let email_verified = match &user_to_edit.email_verified {
    Some(ev) => ev,
    None => &false,
  };

  let email_verification_sent: bool = valkey_conn.exists(format!("verify/{}", &user_email)).await?;

  let countries = COUNTRIES.as_ref();
  let states_map = COUNTRY_STATES.as_ref();

  let user_country: String = user_to_edit.get_country();

  let states = match states_map.get(&user_country) {
    Some(v) => v.states.clone(),
    None => Vec::new(),
  };

  let mut ctx: Context = tera::Context::new();
  ctx.insert("display_name", &display_name);
  ctx.insert("user_initial", &user_initial);
  ctx.insert("countries", &countries);
  ctx.insert("states", &states);
  ctx.insert("my_id", &session.id);
  ctx.insert("is_super", &is_super);
  ctx.insert("user", &user_to_edit);
  ctx.insert("email_verified", &email_verified);
  ctx.insert("verification_sent", &email_verification_sent);
  ctx.insert("user_id_str", &user_to_edit_id.to_string());


  let page: String = match state.tera.render("edit-user-form.html", &ctx) {
    Ok(r) => r,
    Err(e) => {
      // Increment the HTTP 500 counter
      state.metrics.update_http_500_total();
      return Err(e.into())
    },
  };

  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/users/profile");
  cookie.set_same_site(SameSite::Strict);

  Ok(HttpResponse::Ok()
    .cookie(cookie)
    .insert_header((
      "Content-Security-Policy",
      "default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';"
    ))
    .content_type("text/html")
    .body(page))
}

///////////////////////////////////////////////////////////////////////////////////////////////////