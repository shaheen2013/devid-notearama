use actix_web::{web, HttpRequest, HttpResponse, Result};
use redis::aio::MultiplexedConnection;
use uuid::Uuid;


use crate::data::{AdminSession, FetchApiRedirect, SubmissionsBeingReviewed};
use crate::db::model::{Admin, Collection, ContentNotebookLink, NotearamaNotebook, Submission, SubmissionTera, TeraAdmin, User};
use crate::db::query::{get_admin_by_id, get_admins_for_manage_page, get_all_collections_for_user_by_id, get_all_user_notebooks_by_user_id, get_submissions_by_offset, get_user_by_id};
use crate::error::NotearamaWebError;
use crate::middleware::cookies::extract_http_cookie_val;
use crate::state::AppState;
use crate::utilities::auth::is_client_fetch;
use crate::utilities::redis_utils::{get_session, get_submissions_tracker};



// ROUTING ////////////////////////////////////////////////////////////////////////////////////////


pub async fn index(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session.
  let sid = extract_http_cookie_val("adminarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  if session.id == Uuid::nil() {
      // If user is not logged in, send to the Login form.
      return Ok(HttpResponse::Found()
      .append_header(("Location", "/login"))
      .finish()
      )
  } else {
      let admin = get_admin_by_id(&state.pg_pool, session.id).await?;

      if admin.role_id == Some(2) {
        // If super admin send to manage-admins.
        return Ok(HttpResponse::Found()
        .append_header(("Location", "/manage-admins"))
        .finish()
        )
      } else {
        // If admin send to manage-users.
        return Ok(HttpResponse::Found()
        .append_header(("Location", "/manage-users"))
        .finish()
        )
      }
  }
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// ADMINS /////////////////////////////////////////////////////////////////////////////////////////


pub async fn manage_admins(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session
  let sid: String = extract_http_cookie_val("adminarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap(); // 500 Page
  let session: AdminSession = get_session(&mut valkey_conn, &sid).await?; // 500 Page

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

  // Get user
  let admin: Admin = get_admin_by_id(&state.pg_pool, session.id).await?;

  // Get permission level of admin.
  let is_super: bool = admin.is_super_admin();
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

  let admins_list = get_admins_for_manage_page(&state.pg_pool).await?;
  
  let mut tera_admins_list: Vec<TeraAdmin> = Vec::new();
  for admin in admins_list {
    tera_admins_list.push(admin.to_tera_admins())
  }

  println!("Tera Admins List: {:?}", tera_admins_list);
  println!("Display Name: {}", display_name);
  println!("Initial: {}", user_initial);

  let mut ctx: tera::Context = tera::Context::new();
  ctx.insert("display_name", &display_name);
  ctx.insert("user_initial", &user_initial);
  ctx.insert("admins_list", &tera_admins_list);
  ctx.insert("is_super", &is_super);
  ctx.insert("my_id", &session.id);


  let page: String = match state.tera.render("manage-admins.html", &ctx) {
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
      "default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';"
    ))
    .content_type("text/html")
    .body(page))
}


pub async fn manage_users(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session
  let sid: String = extract_http_cookie_val("adminarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap(); // 500 Page
  let session: AdminSession = get_session(&mut valkey_conn, &sid).await?; // 500 Page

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

  // Get user
  let admin: Admin = get_admin_by_id(&state.pg_pool, session.id).await?;

  // Get permission level of admin.
  let is_super: bool = admin.is_super_admin();

  let display_name: String = admin.get_display_name();

  let user_initial = match admin.capitalize_first_char() {
    Some(c) => c,
    // 500 Page
    None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
  };

  let mut ctx: tera::Context = tera::Context::new();
  ctx.insert("display_name", &display_name);
  ctx.insert("user_initial", &user_initial);
  ctx.insert("is_super", &is_super);
  ctx.insert("my_id", &session.id);


  let page: String = match state.tera.render("manage-users.html", &ctx) {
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
      "default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';"
    ))
    .content_type("text/html")
    .body(page))
}


pub async fn manage_submissions(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session
  let sid: String = extract_http_cookie_val("adminarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap(); // 500 Page
  let session: AdminSession = get_session(&mut valkey_conn, &sid).await?; // 500 Page

  println!("PAST SESSION!!!");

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

  // Get user
  let admin: Admin = get_admin_by_id(&state.pg_pool, session.id).await?;

  // Get permission level of admin.
  let is_super: bool = admin.is_super_admin();

  let display_name: String = admin.get_display_name();

  let user_initial = match admin.capitalize_first_char() {
    Some(c) => c,
    // 500 Page
    None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
  };

  // Get submissions
  let submissions_tracker: SubmissionsBeingReviewed = get_submissions_tracker(&mut valkey_conn).await?;
  let submissions: Vec<Submission> = get_submissions_by_offset(&state.pg_pool, 0).await?;
  
  // Because we are indexing into the tracker using sub.id within the template, I could not get it to work using Option<Uuid>, hence, Vec<SubmissionTera>
  let mut tera_submissions: Vec<SubmissionTera> = Vec::new();
  for sub in submissions {
    tera_submissions.push(sub.to_tera()?);
  }

  println!("TRACKER: {:?}", submissions_tracker);

  let mut ctx: tera::Context = tera::Context::new();
  ctx.insert("display_name", &display_name);
  ctx.insert("user_initial", &user_initial);
  ctx.insert("is_super", &is_super);
  ctx.insert("my_id", &session.id);
  ctx.insert("submissions", &tera_submissions);
  ctx.insert("tracker", &submissions_tracker.map);


  let page: String = match state.tera.render("manage-submissions.html", &ctx) {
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
      "default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';"
    ))
    .content_type("text/html")
    .body(page))
}


pub async fn manage_notebooks(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session
  let sid: String = extract_http_cookie_val("adminarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap(); // 500 Page
  let session: AdminSession = get_session(&mut valkey_conn, &sid).await?; // 500 Page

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

  // Get user
  let admin: Admin = get_admin_by_id(&state.pg_pool, session.id).await?;

  // Get permission level of admin.
  let is_super: bool = admin.is_super_admin();

  let display_name: String = admin.get_display_name();

  let user_initial = match admin.capitalize_first_char() {
    Some(c) => c,
    // 500 Page
    None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
  };

  let mut ctx: tera::Context = tera::Context::new();
  ctx.insert("display_name", &display_name);
  ctx.insert("user_initial", &user_initial);
  ctx.insert("is_super", &is_super);
  ctx.insert("my_id", &session.id);


  let page: String = match state.tera.render("manage-notebooks.html", &ctx) {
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
      "default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';"
    ))
    .content_type("text/html")
    .body(page))
}


pub async fn user_content(id: web::Path<Uuid>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session
  let sid: String = extract_http_cookie_val("adminarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap(); // 500 Page
  let session: AdminSession = get_session(&mut valkey_conn, &sid).await?; // 500 Page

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

  // Get user
  let admin: Admin = get_admin_by_id(&state.pg_pool, session.id).await?;

  // Get permission level of admin.
  let is_super: bool = admin.is_super_admin();

  let display_name: String = admin.get_display_name();

  let user_initial = match admin.capitalize_first_char() {
    Some(c) => c,
    // 500 Page
    None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
  };

  let user_id: Uuid = id.into_inner();
  let user: User = get_user_by_id(&state.pg_pool, &user_id).await?;
  let notebooks: Vec<NotearamaNotebook> = get_all_user_notebooks_by_user_id(&state.pg_pool, &user_id).await?;

  let mut notebooks_for_tera: Vec<ContentNotebookLink> = Vec::new();
  for notebook in notebooks {
    notebooks_for_tera.push(notebook.to_content_links(&state.pg_pool).await?);
  }

  let collections: Vec<Collection> = get_all_collections_for_user_by_id(&state.pg_pool, &user_id).await?;

  println!("collections: {:?}", collections);

  let mut ctx: tera::Context = tera::Context::new();
  ctx.insert("display_name", &display_name);
  ctx.insert("user_initial", &user_initial);
  ctx.insert("is_super", &is_super);
  ctx.insert("my_id", &session.id);
  ctx.insert("user", &user);

  ctx.insert("collections", &collections);
  ctx.insert("notebooks", &notebooks_for_tera);


  let page: String = match state.tera.render("user-content.html", &ctx) {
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
      "default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';"
    ))
    .content_type("text/html")
    .body(page))
}



///////////////////////////////////////////////////////////////////////////////////////////////////