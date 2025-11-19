use actix_web::{cookie::{Cookie, SameSite}, web, HttpRequest, HttpResponse};
use redis::{aio::MultiplexedConnection, AsyncCommands};
use uuid::Uuid;


use crate::{
  config_env::GOOGLE_RECAPTCHA_SITE_KEYV2,
  data::{COUNTRIES, COUNTRY_STATES, ResetPasswordCode},
  db::{model::User, query::get_user_by_id},
  error::NotearamaWebError,
  handlers::errors::unauthorized,
  middleware::cookies::extract_http_cookie_val,
  state::AppState,
  utilities::{
    client::capitalize_first_char,
    oauth::SessionUser,
    redis_utils::{get_session, get_reset_pass_token},
    session::get_session_user,
  },
};


// ACCOUNT ////////////////////////////////////////////////////////////////////////////////////////


pub async fn profile(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap(); // 500 Page
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?; // 500 Page

  if session.id == Uuid::nil() {
    state.metrics.update_http_400_total();
    return Ok(unauthorized(state).await?);
  }

  // Get user
  let user: User = get_user_by_id(&state.pg_pool, &session.id).await?;
  let is_publisher: bool = user.is_publisher();


  // The email validation button is adjusted based on the presence of a verification key.
  let email_verification_sent: bool = valkey_conn.exists(format!("verify/{}", user.get_email_ref())).await?;


  let display_name: String = user.get_display_name();

  let user_initial = match capitalize_first_char(&display_name) {
    Some(c) => c,
    // 500 Page
    None => return Err(NotearamaWebError::ActixServer("Could not capitalize username first initial".to_string()))
  };

  let signup_date: String = user.get_created_at();
  let email_verified: bool = user.email_is_verified();

  // Manage the user's location information.
  let states_map = COUNTRY_STATES.as_ref();

  let user_country: String = user.get_country();

  // Obtain state values for the selected country.
  let states = match states_map.get(&user_country) {
    Some(v) => v.states.clone(),
    None => Vec::new(),
  };

  let countries = COUNTRIES.as_ref();

  let mut ctx: tera::Context = tera::Context::new();
  ctx.insert("display_name", &display_name);
  ctx.insert("user_initial", &user_initial);
  ctx.insert("is_publisher", &is_publisher);

  ctx.insert("signup", &signup_date);

  ctx.insert("role", &user.get_role_string());
  ctx.insert("username", &user.username);
  ctx.insert("email", &user.email);
  ctx.insert("email_verified", &email_verified);
  ctx.insert("first_name", &user.first_name);
  ctx.insert("last_name", &user.get_last_name());
  ctx.insert("country", &user_country);
  ctx.insert("countries", &countries);
  ctx.insert("state", &user.get_state());
  ctx.insert("states", &states);
  ctx.insert("city", &user.get_city());
  ctx.insert("phone", &user.get_phone());
  ctx.insert("mobile", &user.get_mobile());

  ctx.insert("verification_sent", &email_verification_sent);

  let page: String = match state.tera.render("profile.html", &ctx) {
    Ok(r) => r,
    Err(e) => {
      // Increment the HTTP 500 counter
      state.metrics.update_http_500_total();
      return Err(e.into()) // 500 Page
    },
  };

  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/profile");
  cookie.set_same_site(SameSite::Strict);

  Ok(HttpResponse::Ok()
    .cookie(cookie)
    .insert_header((
      "Content-Security-Policy",
      "default-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self';"
    ))
    .content_type("text/html")
    .body(page))
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// PASSWORD ///////////////////////////////////////////////////////////////////////////////////////


pub async fn forgot_pass_form(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session.
  let sid: String = extract_http_cookie_val("sidarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  let mut ctx: tera::Context = tera::Context::new();

  ctx.insert("sitekey", &(*GOOGLE_RECAPTCHA_SITE_KEYV2));

  let page: String = match state.tera.render("forgot-pass.html", &ctx) {
    Ok(r) => r,
    Err(e) => {
      // Increment the HTTP 500 counter
      state.metrics.update_http_500_total();
      return Err(e.into())
    },
  };

  // Send Session CSRF Token.
  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/forgot-pass");
  cookie.set_same_site(SameSite::Strict);


  Ok(HttpResponse::Ok()
    .cookie(cookie)
    .insert_header((
      "Content-Security-Policy",
      format!("default-src 'self'; script-src 'self' https://www.google.com https://www.gstatic.com; style-src 'self'; font-src 'self'; img-src 'self' https://www.gstatic.com https://www.google.com; frame-src https://www.google.com; connect-src 'self' https://www.google.com;")
    ))
    .content_type("text/html")
    .body(page))
}


pub async fn reset_pass_form(query: web::Query<ResetPasswordCode>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid: String = extract_http_cookie_val("sidarama", &req);

  let reset_code = match query.code.as_ref() {
    Some(c) => c.clone(),
    None => "_".to_string(),
  };

  if reset_code == "_" {
    return Ok(
      HttpResponse::Found()
      .append_header(("Location", "/errors/401"))
      .finish()
    );
  };

  // Confirm that token is not expired.
  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let reset_code_exists: bool = valkey_conn.exists(&reset_code).await?;

  if reset_code_exists == false {
    return Ok(
      HttpResponse::Found()
      .append_header(("Location", "/errors/401"))
      .finish()
    );
  }

  let mut ctx: tera::Context = tera::Context::new();

  let session: SessionUser = get_session_user(&sid, &mut valkey_conn).await?;

  let user_email: String = get_reset_pass_token(&mut valkey_conn, &reset_code).await?;
  ctx.insert("reset_code", &reset_code);
  ctx.insert("reset_email", &user_email);

  let page: String = match state.tera.render("reset-pass.html", &ctx) {
    Ok(r) => r,
    Err(e) => {
      // Increment the HTTP 500 counter
      state.metrics.update_http_500_total();
      return Err(e.into())
    },
  };

  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/password-reset");
  cookie.set_same_site(SameSite::Strict);

  Ok(HttpResponse::Ok()
    .cookie(cookie)
    .insert_header((
      "Content-Security-Policy",
      format!("default-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self';")
    ))
    .insert_header(("Cache-Control", "no-store, private"))
    .content_type("text/html")
    .body(page))
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// SESSION ////////////////////////////////////////////////////////////////////////////////////////


pub async fn login(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session.
  let sid: String = extract_http_cookie_val("sidarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  // Get Referer header to redirect user back to previous page upon signup success.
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
      format!("default-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self';")
    ))
    .content_type("text/html")
    .body(page))
}


pub async fn signup_form(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session.
  let sid: String = extract_http_cookie_val("sidarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  // Get Referer header to redirect user back to previous page upon signup success.
  let ctx: tera::Context = tera::Context::new();

  let page: String = match state.tera.render("signup.html", &ctx) {
    Ok(r) => r,
    Err(e) => {
      // Increment the HTTP 500 counter
      state.metrics.update_http_500_total();
      return Err(e.into())
    },
  };

  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/signup");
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


///////////////////////////////////////////////////////////////////////////////////////////////////