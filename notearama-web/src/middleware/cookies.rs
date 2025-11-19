use actix_web::{
  body::MessageBody, cookie::{Cookie, CookieJar, SameSite}, dev::{ServiceRequest, ServiceResponse}, middleware::Next, web, Error, HttpRequest,
  HttpMessage,
};

use bytes::Bytes;
use redis::AsyncCommands;
use serde_json::{self};
use uuid::Uuid;

use crate::error::NotearamaWebError;
use crate::state::AppState;
use crate::utilities::headers::extract_svc_header;
use crate::utilities::oauth::{generate_random_base64url_safe_string, AccessTokens, ProtectedRouteBooleans, SessionUser};

#[derive(Debug, Clone)]
pub struct RequestCookies {
    pub jar: CookieJar,
}

pub async fn cookies(req: ServiceRequest, svc: Next<impl MessageBody>)->  Result<ServiceResponse<impl MessageBody>, Error> {
  // Check to see if client has a session token.
  let mut sid: String = extract_svc_cookie_val("sidarama", &req);

  // Check to see if client has a CSRF token.
  let mut csrf: String = extract_svc_cookie_val("seasurfarama", &req);

  let state: web::Data<AppState> = req
  .app_data::<web::Data<AppState>>()
  .cloned()
  .ok_or_else(|| NotearamaWebError::ActixServer("Application State Data not found.".to_string()))?;

  if sid == "_" && csrf == "_" {
    sid = generate_random_base64url_safe_string(64);
    csrf = generate_random_base64url_safe_string(32);

    let ua: String = extract_svc_header("User-Agent", &req)?;

    let ip: String = match req.connection_info().realip_remote_addr() {
      Some(addr) => addr.to_string(),
      None => return Err(NotearamaWebError::ActixServer("Unable to locate client ip address.".to_string()).into()),
    };

    let session: SessionUser = SessionUser {
      id: Uuid::nil(),
      csrf: csrf.to_string(),
      user_agents: vec![ua],
      location: vec!["".to_string()],
      ips: vec![ip],
      access_tokens: AccessTokens {
        evernote: None,
      },
      protected: ProtectedRouteBooleans::new(),
    };

    // Serialize the session struct as bytes for Valkey
    let json_sess: String = serde_json::to_string(&session)?;
    let session_bytes: &[u8] = &Bytes::from(json_sess);

    let mut connection: redis::aio::MultiplexedConnection = state.redis_client
        .get_multiplexed_async_connection()
        .await
        .map_err(|e| NotearamaWebError::Redis(format!("Failed to get Redis connection: {}", e)))?;

    let _: () = connection
        .set_ex(sid.clone(), session_bytes, 21600)
        .await
        .map_err(|e| NotearamaWebError::Redis(format!("Failed to set session in Redis: {}", e)))?;


    let mut cookie_jar = CookieJar::new();
    let cookie = Cookie::build("sidarama", sid.clone())
                                    .path("/")
                                    .http_only(true)
                                    .finish();
    cookie_jar.add(cookie); // Add the cookie to the jar

    req.extensions_mut().insert(RequestCookies { jar: cookie_jar });
  }

  // Call handler function
  let mut res = svc.call(req).await?;

  let session_cookie =   actix_web::cookie::Cookie::build("sidarama", sid)
  .path("/")
  .http_only(true)
  .same_site(SameSite::Lax)
  .finish();

  res.response_mut()
  .add_cookie(&session_cookie)
  .map_err(|e| NotearamaWebError::ActixServer(format!("Failed to add cookie: {}", e)))?;

  Ok(res)
}

pub fn extract_svc_cookie_val(name: &str, req: &ServiceRequest) -> String {
   match req.cookie(name) {
    Some(val) => val.value().to_string(),
    None => "_".to_string(),
  }
}

pub fn extract_http_cookie_val(name: &str, req: &HttpRequest) -> String {
  let mut sid = match req.cookie(name) {
    Some(val) => val.value().to_string(),
    None => "_".to_string(),
  };

  if sid == "_" {
    if let Some(request_cookies) = req.extensions().get::<RequestCookies>() {
      for cookie in request_cookies.jar.iter() {
        if cookie.name() == "sidarama" {
          sid = cookie.value().to_string();
        }
      }
    }
  }
  
  sid
}