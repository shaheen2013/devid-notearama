use actix_web::{cookie::{Cookie, SameSite}, web, HttpRequest, HttpResponse, Result};
use bytes::Bytes;
use evernote::{errors::{EDAMErrorCode, EDAMSystemException, EDAMUserException}, types::Notebook};
use redis::{aio::MultiplexedConnection, AsyncCommands};
use std::collections::HashMap;
use uuid::Uuid;


use crate::{
  data::{CATEGORIES, CATEGORY_MAP_BY_SLUG}, db::{
    model::{NotearamaNote, NotearamaNotebook, NotebookWithNotes, SubmissionQueryResponses, User, NewUserNotebookRating, NewUserNoteRating},
    query::{delete_ev_token, get_all_user_notebooks_by_user_id, get_all_user_notes_by_user_id, get_featured_notebooks, get_most_read_notebooks, get_highest_rated_notebooks, get_new_arrivals_notebooks, get_category_counts, get_notebook_and_notes_by_notebook_id, get_notebooks_by_category_id, get_notebooks_by_category_id_alphabetical, get_user_by_id, get_user_by_username, get_user_submissions, increment_notebook_views, increment_note_views, upsert_user_notebook_rating, upsert_user_note_rating, get_user_notebook_rating, get_user_note_rating, delete_user_notebook_rating, delete_user_note_rating, calculate_notebook_average_rating, calculate_note_average_rating}
  }, error::NotearamaWebError, middleware::cookies::extract_http_cookie_val, state::AppState, utilities::{
    auth::is_client_fetch, client::{capitalize_first_char, FetchApiRedirect}, evernote::{NotearamaNoteStoreSyncClient, NotebookForList}, oauth::SessionUser, redis_utils::get_session, session::get_session_user
  }
};


use super::errors::unauthorized;


// ACCOUNT ////////////////////////////////////////////////////////////////////////////////////////


pub async fn my_collections(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap(); // 500 Page
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?; // 500 Page
  let user_logged_in: bool = session.is_user_logged_in();

  if !user_logged_in {
    state.metrics.update_http_400_total();
    return Ok(unauthorized(state).await?);
  }

  // Get user
  let user: User = get_user_by_id(&state.pg_pool, &session.id).await?;
  let is_publisher: bool = user.is_publisher();

  let display_name: String = user.get_display_name();
  let user_initial = match capitalize_first_char(&display_name) {
    Some(c) => c,
    // 500 Page
    None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
  };

  let mut ctx: tera::Context = tera::Context::new();
  ctx.insert("display_name", &display_name);
  ctx.insert("user_initial", &user_initial);
  ctx.insert("is_publisher", &is_publisher);

  let page: String = match state.tera.render("my-collections.html", &ctx) {
    Ok(r) => r,
    Err(e) => {
      // Increment the HTTP 500 counter
      state.metrics.update_http_500_total();
      return Err(e.into()) // 500 Page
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


pub async fn my_notebooks(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap(); // 500 Page
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?; // 500 Page
  let user_logged_in: bool = session.is_user_logged_in();

  if !user_logged_in {
    state.metrics.update_http_400_total();
    return Ok(unauthorized(state).await?);
  }

  let user: User = get_user_by_id(&state.pg_pool, &session.id).await?;
  let is_publisher: bool = user.is_publisher();

  let display_name: String = user.get_display_name();
  let user_initial = match capitalize_first_char(&display_name) {
    Some(c) => c,
    // 500 Page
    None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
  };

  let mut ctx: tera::Context = tera::Context::new();
  ctx.insert("display_name", &display_name);
  ctx.insert("user_initial", &user_initial);
  ctx.insert("is_publisher", &is_publisher);

  let page: String = match state.tera.render("my-notebooks.html", &ctx) {
    Ok(r) => r,
    Err(e) => {
      // Increment the HTTP 500 counter
      state.metrics.update_http_500_total();
      return Err(e.into()) // 500 Page
    },
  };

  Ok(HttpResponse::Ok()
    .insert_header((
      "Content-Security-Policy",
      "default-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self';"
    ))
    .insert_header(("Cache-Control", "no-store, private"))
    .content_type("text/html")
    .body(page))
}



pub async fn my_submissions(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  println!("[SUBMISSIONS DEBUG] Handler started at: {}", chrono::Utc::now().to_rfc3339());
  
  // Get user session
  println!("[SUBMISSIONS DEBUG] Extracting session cookie...");
  let sid: String = extract_http_cookie_val("sidarama", &req);
  println!("[SUBMISSIONS DEBUG] Session ID extracted: {}", sid);
  
  println!("[SUBMISSIONS DEBUG] Getting Redis connection...");
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap(); // 500 Page
  println!("[SUBMISSIONS DEBUG] Redis connection established");
  
  println!("[SUBMISSIONS DEBUG] Getting session from Redis...");
  let mut session: SessionUser = get_session(&mut valkey_conn, &sid).await?; // 500 Page
  println!("[SUBMISSIONS DEBUG] Session retrieved successfully");
  
  let user_logged_in: bool = session.is_user_logged_in();
  println!("[SUBMISSIONS DEBUG] User logged in: {}", user_logged_in);

  if !user_logged_in {
    state.metrics.update_http_400_total();
    return Ok(unauthorized(state).await?);
  }

  println!("[SUBMISSIONS DEBUG] Getting user from database...");
  let user: User = get_user_by_id(&state.pg_pool, &session.id).await?;
  println!("[SUBMISSIONS DEBUG] User retrieved: {}", user.get_display_name());

  let display_name: String = user.get_display_name();
  let user_initial = match capitalize_first_char(&display_name) {
    Some(c) => c,
    // 500 Page
    None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
  };

  let is_valid_name: bool = user.validate_username();
  let is_publisher: bool = user.is_publisher();
  let return_list: bool = session.protected.notebooks_list;
  println!("[SUBMISSIONS DEBUG] User validation - valid_name: {}, is_publisher: {}, return_list: {}", is_valid_name, is_publisher, return_list);


  // Query database for user's submissions.
  println!("[SUBMISSIONS DEBUG] Querying user submissions from database...");
  let submissions: SubmissionQueryResponses = get_user_submissions(&state.pg_pool, &user.get_id_owned()).await?;
  println!("[SUBMISSIONS DEBUG] User submissions retrieved: {} submissions", submissions.submissions.len());
  
  // Generate a map to easily check if a returned notebook is one that the user has already submitted.
  let mut guid_map: HashMap<String, bool> = submissions.generate_guid_map();

  // Add approved notebooks to map.

  // Get notebooks for this user.
  println!("[SUBMISSIONS DEBUG] Getting user's current notebooks...");
  let notebooks_res: std::result::Result<Vec<NotearamaNotebook>, NotearamaWebError> = get_all_user_notebooks_by_user_id(&state.pg_pool, &user.get_id_owned()).await;
  let current_notebooks = match notebooks_res {
    Ok(n) => {
      println!("[SUBMISSIONS DEBUG] Current notebooks retrieved: {} notebooks", n.len());
      n
    },
    Err(e) => {
      println!("[SUBMISSIONS DEBUG] Error getting current notebooks: {:?}", e);
      Vec::new()
    },
  };

  for notebook in current_notebooks {
    guid_map.insert(notebook.get_id_as_string()?, true);
  }


  let submissions_for_tera = submissions.to_submissions().unwrap();

  // If numbers of submissions are below 10, adjust the number remaining.
  let remaining: i8 = if submissions.submissions.len() >= 10 {
    0 // Already at or above the limit
  } else {
    (10 - submissions.submissions.len()) as i8
  };


  // NEED TO IMPLEMENT AFTER NOTEBOOKS. If number is 10 skip the following block which queries Evernote for the list.

  let mut notebooks_list: Vec<NotebookForList> = Vec::new();
  if return_list {
    println!("[SUBMISSIONS DEBUG] return_list is true, checking for Evernote token...");
    
    if let Some(ev_token) = &session.access_tokens.evernote {
      println!("[SUBMISSIONS DEBUG] Evernote token found, creating client...");
      let mut evernote_client: NotearamaNoteStoreSyncClient = NotearamaNoteStoreSyncClient::new(&ev_token.oauth_token, &ev_token.edam_note_store_url);
      println!("[SUBMISSIONS DEBUG] Evernote client created, calling list_notebooks API...");
      
      let start_time = std::time::Instant::now();
      let ev_notebooks_list: Vec<Notebook> = match evernote_client.list_notebooks(&state.http).await {
        Ok(notebooks) => {
          let duration = start_time.elapsed();
          println!("[SUBMISSIONS DEBUG] Evernote API call successful in {:?}, returned {} notebooks", duration, notebooks.len());
          notebooks
        },
        Err(e) => {
          let duration = start_time.elapsed();
          println!("[SUBMISSIONS DEBUG] Evernote API call failed after {:?} with error: {:?}", duration, e);
          match e {
              thrift::Error::User(ue) => {
                  if let Some(edam_exc) = ue.downcast_ref::<EDAMUserException>() {
                    if edam_exc.error_code == EDAMErrorCode::AUTH_EXPIRED { // If token expired/revoked.
                      // Delete token from db
                      delete_ev_token(&state.pg_pool, &session.id).await?;

                      // Remove Access Token from Valkey
                      session.access_tokens.evernote = None;
                      session.protected.notebooks_list = false;

                      let json_sess: String = serde_json::to_string(&session)?;
                      let session_bytes: &[u8] = &Bytes::from(json_sess);

                      let _: () = valkey_conn.set(&sid, session_bytes).await.map_err(|e| format!("{}", e)).unwrap();
            
                      // Redirect to /oauth/evernote/start
                      return Ok(HttpResponse::Found()
                                  .append_header(("Location", "/oauth/evernote/start"))
                                  .finish()
                      );
                    };
                    return Err(NotearamaWebError::ActixServer(format!("EDAMUserException: error_code: {:?}, parameter: {:?}", edam_exc.error_code, edam_exc.parameter)));
                  } else if let Some(edam_sys_exc) = ue.downcast_ref::<EDAMSystemException>() {
                    return Err(NotearamaWebError::ActixServer(format!("EDAMSystemException: error_code: {:?}, message: {:?}, rate-limit: {}", edam_sys_exc.error_code, edam_sys_exc.message, edam_sys_exc.rate_limit_duration.unwrap_or(0) )));
                  }
              },
              thrift::Error::Application(ae) => {
                return Err(NotearamaWebError::ActixServer(ae.message));
              },
              thrift::Error::Protocol(pe) => {
                return Err(NotearamaWebError::ActixServer(pe.message));
              },
              thrift::Error::Transport(te) => {
                return Err(NotearamaWebError::ActixServer(te.message));
              }
          };  
          return Err(NotearamaWebError::ActixServer("Could not obtain notebooks list from Evernote.".to_string()));        
        },
      };
    
      // Update notebooks_list
      for notebook in ev_notebooks_list {
        let guid = match notebook.guid {
          Some(g) => {
            if let Some(_) = guid_map.get(&g) {
              continue;
            }
            // Eventually we need to do the same with approved notebooks!
            g.clone()
          },
          None => {
            continue;
          }
        };

        let name = match notebook.name {
          Some(n) => n.clone(),
          None => {
            continue;
          }
        };

        let platform_created = match notebook.service_created {
          Some(sc) => sc as u64,
          None => {
            continue;
          }
        };

        let platform_updated = match notebook.service_updated {
          Some(su) => su as u64,
          None => {
            continue;
          }
        };

        let notebook_for_list: NotebookForList = NotebookForList { guid, name, platform_created, platform_updated };
        notebooks_list.push(notebook_for_list);
      }
    }

  }

  if remaining <= 0 {
    // If user has 10 submissions, render the alternate menu.
    notebooks_list = Vec::new();
  }

  let mut ctx: tera::Context = tera::Context::new();
  ctx.insert("display_name", &display_name);
  ctx.insert("user_initial", &user_initial);
  ctx.insert("is_valid_email", &user.email_verified);
  ctx.insert("is_valid_name", &is_valid_name);
  ctx.insert("is_publisher", &is_publisher);
  ctx.insert("return_list", &return_list);
  ctx.insert("notebooks", &notebooks_list);
  ctx.insert("remaining", &remaining);
  ctx.insert("current_submissions", &submissions_for_tera);

  println!("[SUBMISSIONS DEBUG] Rendering template...");
  let page: String = match state.tera.render("my-submissions.html", &ctx) {
    Ok(r) => {
      println!("[SUBMISSIONS DEBUG] Template rendered successfully, {} characters", r.len());
      r
    },
    Err(e) => {
      println!("[SUBMISSIONS DEBUG] Template rendering failed: {:?}", e);
      // Increment the HTTP 500 counter
      state.metrics.update_http_500_total();
      return Err(e.into()) // 500 Page
    },
  };

  // Reset boolean for the notebook list.
  session.protected.notebooks_list = false;

  println!("[SUBMISSIONS DEBUG] Updating session in Redis...");
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let _: () = valkey_conn.set(&sid, session_bytes).await.map_err(|e| format!("{}", e)).unwrap();
  println!("[SUBMISSIONS DEBUG] Session updated in Redis");

  println!("[SUBMISSIONS DEBUG] Handler completed successfully at: {}", chrono::Utc::now().to_rfc3339());
  Ok(HttpResponse::Ok()
    .insert_header((
      "Content-Security-Policy",
      "default-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self';"
    ))
    .content_type("text/html")
    .body(page))
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// EMAIL //////////////////////////////////////////////////////////////////////////////////////////


pub async fn email_verification_confirmation_page(state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let ctx: tera::Context = tera::Context::new();
  let page: String = match state.tera.render("email-verified.html", &ctx) {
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
      format!("default-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self';")
    ))
    .insert_header(("Cache-Control", "no-store, private"))
    .content_type("text/html")
    .body(page))
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// FRONTEND GENERAL HANDLERS //////////////////////////////////////////////////////////////////////

pub async fn index(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session.
  let sid: String = extract_http_cookie_val("sidarama", &req);

  // If this is the first request made by client, there is no session cookie set, so default to Featured page.
  if sid == "_" {
    return Ok(HttpResponse::Found()
    .append_header(("Location", "/featured"))
    .finish());
  }

  // Get session from valkey
  let mut connection: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap();
  let session_user: crate::utilities::oauth::SessionUser = get_session_user(&sid, &mut connection).await?;

  if !session_user.is_user_logged_in() {
      // If user is not logged in, send to the Featured page.
      return Ok(HttpResponse::Found()
      .append_header(("Location", "/login"))
      .finish()
      )
  } else {
    // If user is logged in, send to...
    return Ok(HttpResponse::Found()
    .append_header(("Location", "/featured"))
    .finish()
    )
  }

}


///////////////////////////////////////////////////////////////////////////////////////////////////


// FRONTEND NAVBAR HANDLERS ///////////////////////////////////////////////////////////////////////

pub async fn featured(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session.
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap();
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  let user_logged_in: bool = session.is_user_logged_in();
  let mut ctx: tera::Context = tera::Context::new();

  if user_logged_in {
    // Get user from postgres and use first_name value or username value for display_name.
    let user: User = get_user_by_id(&state.pg_pool, &session.id).await?;

    let display_name: String = user.get_display_name();
    let user_initial = match capitalize_first_char(&display_name) {
      Some(c) => c,
      // 500 Page
      None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
    };

    // Get featured notebooks from database
    let featured_notebooks: Vec<NotearamaNotebook> = get_featured_notebooks(&state.pg_pool).await?;

    // Create a processed version with category strings and formatted rating for the template
    let mut processed_notebooks = Vec::new();
    for notebook in featured_notebooks {
        let category_str = notebook.get_category_str_owned();
        let rating_formatted = match notebook.rating {
            Some(r) => format!("{:.1}", r),
            None => "".to_string(),
        };
        processed_notebooks.push(serde_json::json!({
            "id": notebook.id,
            "user_id": notebook.user_id,
            "category": notebook.category,
            "category_str": category_str,
            "featured": notebook.featured,
            "title": notebook.title,
            "notebook_url": notebook.notebook_url,
            "total_notes": notebook.total_notes,
            "views": notebook.views,
            "rating": notebook.rating,
            "rating_formatted": rating_formatted,
            "platform_created_at": notebook.platform_created_at,
            "platform_updated_at": notebook.platform_updated_at,
            "created_at": notebook.created_at,
            "updated_at": notebook.updated_at
        }));
    }

    ctx.insert("user_logged_in", &user_logged_in);
    ctx.insert("display_name", &display_name);
    ctx.insert("user_initial", &user_initial);
    ctx.insert("featured_notebooks", &processed_notebooks);

    let page: String = match state.tera.render("featured.html", &ctx) {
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
  } else {
    state.metrics.update_http_400_total();
    return Ok(unauthorized(state).await?);
  }
}

pub async fn most_read(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session.
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap();
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  let user_logged_in: bool = session.is_user_logged_in();
  let mut ctx: tera::Context = tera::Context::new();

  if user_logged_in {
    // Get user from postgres and use first_name value or username value for display_name.
    let user: User = get_user_by_id(&state.pg_pool, &session.id).await?;

    let display_name: String = user.get_display_name();
    let user_initial = match capitalize_first_char(&display_name) {
      Some(c) => c,
      // 500 Page
      None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
    };

    // Get most read notebooks from database
    let most_read_notebooks: Vec<NotearamaNotebook> = get_most_read_notebooks(&state.pg_pool).await?;

    // Create a processed version with category strings and formatted rating for the template
    let mut processed_notebooks = Vec::new();
    for notebook in most_read_notebooks {
        let category_str = notebook.get_category_str_owned();
        let rating_formatted = match notebook.rating {
            Some(r) => format!("{:.1}", r),
            None => "".to_string(),
        };
        processed_notebooks.push(serde_json::json!({
            "id": notebook.id,
            "user_id": notebook.user_id,
            "category": notebook.category,
            "category_str": category_str,
            "featured": notebook.featured,
            "title": notebook.title,
            "notebook_url": notebook.notebook_url,
            "total_notes": notebook.total_notes,
            "views": notebook.views,
            "rating": notebook.rating,
            "rating_formatted": rating_formatted,
            "platform_created_at": notebook.platform_created_at,
            "platform_updated_at": notebook.platform_updated_at,
            "created_at": notebook.created_at,
            "updated_at": notebook.updated_at
        }));
    }

    ctx.insert("user_logged_in", &user_logged_in);
    ctx.insert("display_name", &display_name);
    ctx.insert("user_initial", &user_initial);
    ctx.insert("featured_notebooks", &processed_notebooks);

    let page: String = match state.tera.render("most-read.html", &ctx) {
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
  } else {
    state.metrics.update_http_400_total();
    return Ok(unauthorized(state).await?);
  }
}

pub async fn highest_rated(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session.
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap();
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  let user_logged_in: bool = session.is_user_logged_in();
  let mut ctx: tera::Context = tera::Context::new();

  if user_logged_in {
    // Get user from postgres and use first_name value or username value for display_name.
    let user: User = get_user_by_id(&state.pg_pool, &session.id).await?;

    let display_name: String = user.get_display_name();
    let user_initial = match capitalize_first_char(&display_name) {
      Some(c) => c,
      // 500 Page
      None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
    };

    // Get highest rated notebooks from database
    let highest_rated_notebooks: Vec<NotearamaNotebook> = get_highest_rated_notebooks(&state.pg_pool).await?;

    // Create a processed version with category strings and formatted rating for the template
    let mut processed_notebooks = Vec::new();
    for notebook in highest_rated_notebooks {
        let category_str = notebook.get_category_str_owned();
        let rating_formatted = match notebook.rating {
            Some(r) => format!("{:.1}", r),
            None => "".to_string(),
        };
        processed_notebooks.push(serde_json::json!({
            "id": notebook.id,
            "user_id": notebook.user_id,
            "category": notebook.category,
            "category_str": category_str,
            "featured": notebook.featured,
            "title": notebook.title,
            "notebook_url": notebook.notebook_url,
            "total_notes": notebook.total_notes,
            "views": notebook.views,
            "rating": notebook.rating,
            "rating_formatted": rating_formatted,
            "platform_created_at": notebook.platform_created_at,
            "platform_updated_at": notebook.platform_updated_at,
            "created_at": notebook.created_at,
            "updated_at": notebook.updated_at
        }));
    }

    ctx.insert("user_logged_in", &user_logged_in);
    ctx.insert("display_name", &display_name);
    ctx.insert("user_initial", &user_initial);
    ctx.insert("featured_notebooks", &processed_notebooks);

    let page: String = match state.tera.render("highest-rated.html", &ctx) {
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
  } else {
    state.metrics.update_http_400_total();
    return Ok(unauthorized(state).await?);
  }
}

pub async fn popular(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session.
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap();
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  let user_logged_in: bool = session.is_user_logged_in();
  let mut ctx: tera::Context = tera::Context::new();

  if user_logged_in {
    // Get user from postgres and use first_name value or username value for display_name.
    let user: User = get_user_by_id(&state.pg_pool, &session.id).await?;
  
    let display_name: String = user.get_display_name();
    let user_initial = match capitalize_first_char(&display_name) {
      Some(c) => c,
      // 500 Page
      None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
    };

    ctx.insert("user_logged_in", &user_logged_in);
    ctx.insert("display_name", &display_name);
    ctx.insert("user_initial", &user_initial);

    let page: String = match state.tera.render("popular.html", &ctx) {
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
  } else {
    let page: String = match state.tera.render("popular.html", &ctx) {
      Ok(r) => r,
      Err(e) => {
        // Increment the HTTP 500 counter
        state.metrics.update_http_500_total(); // 500 Page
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
}

pub async fn new(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap(); // 500 Page
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?; // 500 Page

  let user_logged_in: bool = session.is_user_logged_in();
  let mut ctx: tera::Context = tera::Context::new();

  if user_logged_in {
    // Get user from postgres and use first_name value or username value for display_name.
    let user: User = get_user_by_id(&state.pg_pool, &session.id).await?; // 500 Page

    // Get user name info for header.
    let display_name: String = user.get_display_name();
    let user_initial = match capitalize_first_char(&display_name) {
      Some(c) => c,
      // 500 Page
      None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
    };

    // Get new arrivals notebooks from database
    let new_arrivals_notebooks: Vec<NotearamaNotebook> = get_new_arrivals_notebooks(&state.pg_pool).await?;

    // Create a processed version with category strings and formatted rating for the template
    let mut processed_notebooks = Vec::new();
    for notebook in new_arrivals_notebooks {
        let category_str = notebook.get_category_str_owned();
        let rating_formatted = match notebook.rating {
            Some(r) => format!("{:.1}", r),
            None => "".to_string(),
        };
        processed_notebooks.push(serde_json::json!({
            "id": notebook.id,
            "user_id": notebook.user_id,
            "category": notebook.category,
            "category_str": category_str,
            "featured": notebook.featured,
            "title": notebook.title,
            "notebook_url": notebook.notebook_url,
            "total_notes": notebook.total_notes,
            "views": notebook.views,
            "rating": notebook.rating,
            "rating_formatted": rating_formatted,
            "platform_created_at": notebook.platform_created_at,
            "platform_updated_at": notebook.platform_updated_at,
            "created_at": notebook.created_at,
            "updated_at": notebook.updated_at
        }));
    }

    ctx.insert("user_logged_in", &user_logged_in);
    ctx.insert("display_name", &display_name);
    ctx.insert("user_initial", &user_initial);
    ctx.insert("featured_notebooks", &processed_notebooks);

    let page: String = match state.tera.render("new-arrivals.html", &ctx) {
      Ok(r) => r,
      Err(e) => {
        // Increment the HTTP 500 counter
        state.metrics.update_http_500_total(); // 500 Page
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
  } else {
    state.metrics.update_http_400_total();
    return Ok(unauthorized(state).await?);
  }
}

pub async fn categories(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session.
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap(); // 500 Page
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?; // 500 Page

  let user_logged_in: bool = session.is_user_logged_in();
  let mut ctx: tera::Context = tera::Context::new();

  if user_logged_in {
    // Get user from postgres and use first_name value or username value for display_name.
    let user: User = get_user_by_id(&state.pg_pool, &session.id).await?; // 500 Page

    let display_name: String = user.get_display_name();
    let user_initial = match capitalize_first_char(&display_name) {
      Some(c) => c,
      // 500 Page
      None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
    };

    // Get category counts from database
    let category_counts: Vec<(i32, i64)> = get_category_counts(&state.pg_pool).await?;
    
    // Create a map of category_id -> count for easy lookup
    let mut count_map = std::collections::HashMap::new();
    for (category_id, count) in category_counts {
      count_map.insert(category_id, count);
    }

    // Create processed categories with counts
    let mut processed_categories = Vec::new();
    for category_item in CATEGORIES.iter() {
      let category_id = category_item.id;
      let count = count_map.get(&category_id).unwrap_or(&0);
      
      // Create slug from category name
      let slug = category_item.category
        .to_lowercase()
        .replace(" ", "-")
        .replace("&", "")
        .replace("/", "-");
      
      processed_categories.push(serde_json::json!({
        "id": category_id,
        "name": category_item.category,
        "count": count,
        "slug": slug
      }));
    }

    ctx.insert("user_logged_in", &user_logged_in);
    ctx.insert("display_name", &display_name);
    ctx.insert("user_initial", &user_initial);
    ctx.insert("categories", &processed_categories);

    let page: String = match state.tera.render("categories.html", &ctx) {
      Ok(r) => r,
      Err(e) => {
        // Increment the HTTP 500 counter
        state.metrics.update_http_500_total(); // 500 Page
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
  } else {
    state.metrics.update_http_400_total();
    return Ok(unauthorized(state).await?);
  }
}


pub async fn single_category(path: web::Path<String>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session.
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap(); // 500 Page
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?; // 500 Page

  let user_logged_in: bool = session.is_user_logged_in();
  
  let category_slug: String = path.into_inner();

  let category_id = match CATEGORY_MAP_BY_SLUG.get(category_slug.as_str()) {
    Some(id) => *id,
    None => {
      return Err(NotearamaWebError::ActixServer("Invalid category given.".to_string()));
    },
  };

  // Get category name from CATEGORIES array
  let category_name = CATEGORIES.iter()
    .find(|item| item.id == category_id)
    .map(|item| item.category)
    .unwrap_or("Unknown Category");

  // Get notebooks in alphabetical order
  let notebooks = get_notebooks_by_category_id_alphabetical(&state.pg_pool, category_id).await?;

  // Create processed notebooks with category strings and formatted ratings
  let mut processed_notebooks = Vec::new();
  for notebook in notebooks {
      let category_str = notebook.get_category_str_owned();
      let rating_formatted = match notebook.rating {
          Some(r) => format!("{:.1}", r),
          None => "".to_string(),
      };
      processed_notebooks.push(serde_json::json!({
          "id": notebook.id,
          "user_id": notebook.user_id,
          "category": notebook.category,
          "category_str": category_str,
          "featured": notebook.featured,
          "title": notebook.title,
          "notebook_url": notebook.notebook_url,
          "total_notes": notebook.total_notes,
          "views": notebook.views,
          "rating": notebook.rating,
          "rating_formatted": rating_formatted,
          "platform_created_at": notebook.platform_created_at,
          "platform_updated_at": notebook.platform_updated_at,
          "created_at": notebook.created_at,
          "updated_at": notebook.updated_at
      }));
  }

  let mut ctx = tera::Context::new();
  ctx.insert("category_name", category_name);
  ctx.insert("featured_notebooks", &processed_notebooks);

  if user_logged_in {
    // Get user from postgres and use first_name value or username value for display_name.
    let user: User = get_user_by_id(&state.pg_pool, &session.id).await?; // 500 Page

    let display_name: String = user.get_display_name();
    let user_initial = match capitalize_first_char(&display_name) {
      Some(c) => c,
      // 500 Page
      None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
    };

    ctx.insert("user_logged_in", &user_logged_in);
    ctx.insert("display_name", &display_name);
    ctx.insert("user_initial", &user_initial);

    let page: String = match state.tera.render("category-results.html", &ctx) {
      Ok(r) => r,
      Err(e) => {
        // Increment the HTTP 500 counter
        state.metrics.update_http_500_total(); // 500 Page
        return Err(e.into())
      },
    };

    Ok(HttpResponse::Ok().insert_header((
        "Content-Security-Policy",
        "default-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self';"
      ))
      .content_type("text/html")
      .body(page))
  } else {
    state.metrics.update_http_400_total();
    return Ok(unauthorized(state).await?);
  }
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// NOTEBOOKS //////////////////////////////////////////////////////////////////////////////////////


pub async fn notebook_view(path: web::Path<(String, Uuid, Uuid)>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get session.
  let sid: String = extract_http_cookie_val("sidarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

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

  let user: User = get_user_by_id(&state.pg_pool, &session.id).await?;
  let display_name: String = user.get_display_name();

  let user_initial = match user.capitalize_first_char() {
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
  ctx.insert("publisher", &publisher);
  ctx.insert("notebook", &notebook_with_notes.notebook);
  ctx.insert("note_to_render", &note_to_render);
  ctx.insert("notes", &notebook_with_notes.notes);
  ctx.insert("categories", &CATEGORIES);
  ctx.insert("current_category", notebook_with_notes.notebook.get_category_str_ref());


  let page: String = match state.tera.render("view-notebook.html", &ctx) {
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
      format!("default-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self';")
    ))
    .content_type("text/html")
    .body(page))
}

// API endpoint for fetching notebook data for modal
pub async fn notebook_api(path: web::Path<Uuid>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let notebook_id = path.into_inner();
  
  // Get user session for user ratings
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?;
  
  // Get notebook and notes data
  let notebook_with_notes: NotebookWithNotes = get_notebook_and_notes_by_notebook_id(&state.pg_pool, &notebook_id).await?;
  
  // Get the publisher user
  let user_id = notebook_with_notes.notebook.user_id.ok_or_else(|| NotearamaWebError::ActixServer("Notebook has no user_id".to_string()))?;
  let publisher: User = get_user_by_id(&state.pg_pool, &user_id).await?;
  
  // Get user's rating for the notebook (if logged in)
  let user_notebook_rating = if session.id != Uuid::nil() {
    get_user_notebook_rating(&state.pg_pool, &session.id, &notebook_id).await.ok().flatten()
  } else {
    None
  };
  
  // Get user's ratings for all notes (if logged in)
  let mut user_note_ratings = std::collections::HashMap::new();
  if session.id != Uuid::nil() {
    for note in &notebook_with_notes.notes {
      if let Some(note_id) = note.id {
        if let Ok(rating) = get_user_note_rating(&state.pg_pool, &session.id, &note_id).await {
          user_note_ratings.insert(note_id, rating.map(|r| r.rating));
        }
      }
    }
  }
  
  // Format rating like in the featured handler
  let rating_formatted = match notebook_with_notes.notebook.rating {
    Some(r) => format!("{:.1}", r),
    None => "".to_string(),
  };
  
  // Prepare response data
  let response_data = serde_json::json!({
    "notebook": {
      "id": notebook_with_notes.notebook.id,
      "user_id": notebook_with_notes.notebook.user_id,
      "category": notebook_with_notes.notebook.category,
      "featured": notebook_with_notes.notebook.featured,
      "title": notebook_with_notes.notebook.title,
      "notebook_url": notebook_with_notes.notebook.notebook_url,
      "total_notes": notebook_with_notes.notebook.total_notes,
      "views": notebook_with_notes.notebook.views,
      "rating": notebook_with_notes.notebook.rating,
      "rating_formatted": rating_formatted,
      "platform_created_at": notebook_with_notes.notebook.platform_created_at,
      "platform_updated_at": notebook_with_notes.notebook.platform_updated_at,
      "created_at": notebook_with_notes.notebook.created_at,
      "updated_at": notebook_with_notes.notebook.updated_at
    },
    "publisher": {
      "id": publisher.id,
      "username": publisher.username,
      "email": publisher.email,
      "first_name": publisher.first_name,
      "last_name": publisher.last_name
    },
    "notes": notebook_with_notes.notes.iter().map(|note| {
      let note_rating_formatted = match note.rating {
        Some(r) => format!("{:.1}", r),
        None => "".to_string(),
      };
      serde_json::json!({
        "id": note.id,
        "title": note.title,
        "snippet": note.snippet,
        "content": note.content,
        "views": note.views,
        "rating": note.rating,
        "rating_formatted": note_rating_formatted,
        "css_file_url": note.css_file_url,
        "css_file_hash": note.css_file_hash,
        "created_at": note.created_at,
        "updated_at": note.updated_at
      })
    }).collect::<Vec<_>>(),
    "note_to_render": if !notebook_with_notes.notes.is_empty() {
      let first_note = &notebook_with_notes.notes[0];
      let note_rating_formatted = match first_note.rating {
        Some(r) => format!("{:.1}", r),
        None => "".to_string(),
      };
      serde_json::json!({
        "id": first_note.id,
        "title": first_note.title,
        "snippet": first_note.snippet,
        "content": first_note.content,
        "views": first_note.views,
        "rating": first_note.rating,
        "rating_formatted": note_rating_formatted,
        "css_file_url": first_note.css_file_url,
        "css_file_hash": first_note.css_file_hash,
        "created_at": first_note.created_at,
        "updated_at": first_note.updated_at
      })
    } else {
      serde_json::Value::Null
    },
    "current_category": notebook_with_notes.notebook.get_category_str_ref(),
    "user_notebook_rating": user_notebook_rating.map(|r| r.rating),
    "user_note_ratings": user_note_ratings
  });
  
  Ok(HttpResponse::Ok()
    .content_type("application/json")
    .json(response_data))
}

// API endpoint for incrementing notebook view count
pub async fn increment_notebook_view_api(path: web::Path<Uuid>, _req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let notebook_id = path.into_inner();
  
  // Increment the view count
  increment_notebook_views(&state.pg_pool, &notebook_id).await?;
  
  Ok(HttpResponse::Ok()
    .content_type("application/json")
    .json(serde_json::json!({
      "success": true,
      "notebook_id": notebook_id
    })))
}

// API endpoint for incrementing note view count
pub async fn increment_note_view_api(path: web::Path<Uuid>, _req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let note_id = path.into_inner();
  
  // Increment the view count
  increment_note_views(&state.pg_pool, &note_id).await?;
  
  Ok(HttpResponse::Ok()
    .content_type("application/json")
    .json(serde_json::json!({
      "success": true,
      "note_id": note_id
    })))
}

// API endpoint for rating a notebook
pub async fn rate_notebook_api(path: web::Path<Uuid>, rating_data: web::Json<serde_json::Value>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let notebook_id = path.into_inner();
  
  // Get user session
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?;
  
  if session.id == Uuid::nil() {
    return Ok(HttpResponse::Unauthorized()
      .json(serde_json::json!({
        "error": "Authentication required"
      })));
  }
  
  // Extract rating from request body
  let rating: f64 = rating_data["rating"].as_f64().unwrap_or(0.0);
  
  // Validate rating range
  if rating < 0.0 || rating > 5.0 {
    return Ok(HttpResponse::BadRequest()
      .json(serde_json::json!({
        "error": "Rating must be between 0.0 and 5.0"
      })));
  }
  
  // Create rating record
  let new_rating = NewUserNotebookRating {
    user_id: session.id,
    notebook_id,
    rating,
  };
  
  // Upsert the rating
  let _rating_record = upsert_user_notebook_rating(&state.pg_pool, &new_rating).await?;
  
  // Recalculate the average rating
  let new_average = calculate_notebook_average_rating(&state.pg_pool, &notebook_id).await?;
  
  Ok(HttpResponse::Ok()
    .content_type("application/json")
    .json(serde_json::json!({
      "success": true,
      "notebook_id": notebook_id,
      "user_rating": rating,
      "average_rating": new_average
    })))
}

// API endpoint for rating a note
pub async fn rate_note_api(path: web::Path<Uuid>, rating_data: web::Json<serde_json::Value>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let note_id = path.into_inner();
  
  // Get user session
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?;
  
  if session.id == Uuid::nil() {
    return Ok(HttpResponse::Unauthorized()
      .json(serde_json::json!({
        "error": "Authentication required"
      })));
  }
  
  // Extract rating from request body
  let rating: f64 = rating_data["rating"].as_f64().unwrap_or(0.0);
  
  // Validate rating range
  if rating < 0.0 || rating > 5.0 {
    return Ok(HttpResponse::BadRequest()
      .json(serde_json::json!({
        "error": "Rating must be between 0.0 and 5.0"
      })));
  }
  
  // Create rating record
  let new_rating = NewUserNoteRating {
    user_id: session.id,
    note_id,
    rating,
  };
  
  // Upsert the rating
  let _rating_record = upsert_user_note_rating(&state.pg_pool, &new_rating).await?;
  
  // Recalculate the average rating
  let new_average = calculate_note_average_rating(&state.pg_pool, &note_id).await?;
  
  Ok(HttpResponse::Ok()
    .content_type("application/json")
    .json(serde_json::json!({
      "success": true,
      "note_id": note_id,
      "user_rating": rating,
      "average_rating": new_average
    })))
}

// API endpoint for clearing a notebook rating
pub async fn clear_notebook_rating_api(path: web::Path<Uuid>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let notebook_id = path.into_inner();
  
  // Get user session
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?;
  
  if session.id == Uuid::nil() {
    return Ok(HttpResponse::Unauthorized()
      .json(serde_json::json!({
        "error": "Authentication required"
      })));
  }
  
  // Delete the user's rating
  delete_user_notebook_rating(&state.pg_pool, &session.id, &notebook_id).await?;
  
  // Recalculate the average rating
  let new_average = calculate_notebook_average_rating(&state.pg_pool, &notebook_id).await?;
  
  Ok(HttpResponse::Ok()
    .content_type("application/json")
    .json(serde_json::json!({
      "success": true,
      "notebook_id": notebook_id,
      "average_rating": new_average
    })))
}

// API endpoint for clearing a note rating
pub async fn clear_note_rating_api(path: web::Path<Uuid>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let note_id = path.into_inner();
  
  // Get user session
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?;
  
  if session.id == Uuid::nil() {
    return Ok(HttpResponse::Unauthorized()
      .json(serde_json::json!({
        "error": "Authentication required"
      })));
  }
  
  // Delete the user's rating
  delete_user_note_rating(&state.pg_pool, &session.id, &note_id).await?;
  
  // Recalculate the average rating
  let new_average = calculate_note_average_rating(&state.pg_pool, &note_id).await?;
  
  Ok(HttpResponse::Ok()
    .content_type("application/json")
    .json(serde_json::json!({
      "success": true,
      "note_id": note_id,
      "average_rating": new_average
    })))
}

// API endpoint for getting user ratings for a notebook
pub async fn get_notebook_user_rating_api(path: web::Path<Uuid>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let notebook_id = path.into_inner();
  
  // Get user session
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?;
  
  if session.id == Uuid::nil() {
    return Ok(HttpResponse::Unauthorized()
      .json(serde_json::json!({
        "error": "Authentication required"
      })));
  }
  
  // Get user's rating
  let user_rating = get_user_notebook_rating(&state.pg_pool, &session.id, &notebook_id).await?;
  
  Ok(HttpResponse::Ok()
    .content_type("application/json")
    .json(serde_json::json!({
      "notebook_id": notebook_id,
      "user_rating": user_rating.map(|r| r.rating)
    })))
}

// API endpoint for getting user ratings for notes
pub async fn get_notes_user_ratings_api(note_ids: web::Json<Vec<Uuid>>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?;
  
  if session.id == Uuid::nil() {
    return Ok(HttpResponse::Unauthorized()
      .json(serde_json::json!({
        "error": "Authentication required"
      })));
  }
  
  let mut user_ratings = std::collections::HashMap::new();
  
  // Get user's rating for each note
  for note_id in &*note_ids {
    if let Ok(rating) = get_user_note_rating(&state.pg_pool, &session.id, note_id).await {
      user_ratings.insert(*note_id, rating.map(|r| r.rating));
    }
  }
  
  Ok(HttpResponse::Ok()
    .content_type("application/json")
    .json(serde_json::json!({
      "user_ratings": user_ratings
    })))
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// PASSWORD ///////////////////////////////////////////////////////////////////////////////////////


pub async fn pass_reset_email_confirmation_page(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session.
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  if session.protected.pass_reset_sent == false {
    return Ok(HttpResponse::Found()
                .append_header(("Location", "/"))
                .finish()
    )
  } else {
    // Remove the ephemeral token from the session.
    session.protected.pass_reset_sent = false;
    // Serialize the session struct as bytes for Valkey
    let json_sess: String = serde_json::to_string(&session)?;
    let session_bytes: &[u8] = &Bytes::from(json_sess);

    let mut connection: redis::aio::MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
    let _: () = connection.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();
  }

  let ctx: tera::Context = tera::Context::new();
  let page: String = match state.tera.render("pass-reset-sent.html", &ctx) {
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
      format!("default-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self';")
    ))
    .insert_header(("Cache-Control", "no-store, private"))
    .content_type("text/html")
    .body(page))
}

pub async fn pass_reset_confirmation_page(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session.
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  if session.protected.pass_reset_success == false {
    return Ok(HttpResponse::Found()
                .append_header(("Location", "/"))
                .finish()
    )
  } else {
    // Remove the ephemeral token from the session.
    session.protected.pass_reset_success = false;
    // Serialize the session struct as bytes for Valkey
    let json_sess: String = serde_json::to_string(&session)?;
    let session_bytes: &[u8] = &Bytes::from(json_sess);

    let mut connection: redis::aio::MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
    let _: () = connection.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();
  }

  let ctx: tera::Context = tera::Context::new();
  let page: String = match state.tera.render("pass-reset-complete.html", &ctx) {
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
      format!("default-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self';")
    ))
    .insert_header(("Cache-Control", "no-store, private"))
    .content_type("text/html")
    .body(page))
}


///////////////////////////////////////////////////////////////////////////////////////////////////