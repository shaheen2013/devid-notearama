use actix_web::{cookie::{Cookie, SameSite}, http::StatusCode, web::{self, Json}, HttpRequest, HttpResponse};
use bytes::Bytes;
use chrono::{NaiveDateTime, Utc};
use redis::aio::MultiplexedConnection;
use redis::AsyncCommands;
use serde_json::json;
use uuid::Uuid;


use crate::{
  config_env::{OAUTH_GOOGLE_AUTH_URL, OAUTH_GOOGLE_CLIENT_ID, OAUTH_GOOGLE_REDIRECT, OAUTH_GOOGLE_SCOPE, OAUTH_GOOGLE_SECRET, OAUTH_GOOGLE_TOKEN_URL}, data::{AdminSession, ApprovalData, CategoryForUpdate, CreatingAdmin, FetchApiRedirect, SearchNotebooksByTitle, SearchUserByEmail, SubmissionCreateAdmin, SubmissionRejection, SubmissionsBeingReviewed}, db::{
    model::{Admin, AdminDataVerified, CollectionNotebookNoteIds, NotearamaNote, NotearamaNotebook, Sitemap, Submission, SubmittedNote, User, UserDataVerified, UserDataVerifiedEdit, UserSearchResult}, query::{create_notebook_with_notes, create_or_update_user_sitemap_entry, delete_admin, delete_notebook, delete_submission, delete_user, flip_featured, generate_sitemapindex, get_admin_by_email, get_admin_by_id, get_all_ids_to_generate_sitemap_urls_for_collections, get_all_user_notes_by_user_id, get_all_user_sitemaps, get_submission, get_submission_notes, get_user_by_id, query_create_admin, query_create_user, query_notebooks_by_title, query_users_by_email, update_admin_profile, update_notebook_category_query, update_sitemap_on_user, update_sitemapindex, update_user_profile, update_user_role}}, error::{ClientError, NotearamaWebError}, handlers::errors::{forbidden}, middleware::cookies::extract_http_cookie_val, state::AppState, utilities::{
      auth::is_client_fetch, headers::extract_http_header, oauth::{generate_code_challenge, generate_code_verifier, generate_random_base64url_safe_string, get_google_user, url_encode, verify_google_id_token, Claims, GoogleOAuthResponse, GoogleOAuthState, GoogleOauthCallback}, redis_utils::{get_session, get_submissions_tracker}
    }
};

// ADMINS /////////////////////////////////////////////////////////////////////////////////////////


pub async fn create_admin(body: web::Json<SubmissionCreateAdmin>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
    let sid: String = extract_http_cookie_val("adminarama", &req);

    let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap(); // 500 Page
    let mut session: AdminSession = get_session(&mut valkey_conn, &sid).await?; // 500 Page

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

    // Get admin
    let admin: Admin = get_admin_by_id(&state.pg_pool, session.id).await?;

    // Get permission level of admin.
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

    // CSRF
    let csrf_cookie: String = extract_http_header("SEASURF", &req)?;

    if session.csrf != csrf_cookie {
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

    // Update session struct with new csrf and save to valkey
    let new_csrf: String = generate_random_base64url_safe_string(32);

    session.csrf = new_csrf;

    // Serialize the session struct as bytes for Valkey
    let json_sess: String = serde_json::to_string(&session)?;
    let session_bytes: &[u8] = &Bytes::from(json_sess);

    let _: () = valkey_conn.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();

    // Send the new cookie with response. Even if it is an error response, we have consumed the previous token.
    let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
    cookie.set_path("/admins/create");
    cookie.set_same_site(SameSite::Strict);

    // Check body values and pass to create
    let admin_to_create: CreatingAdmin = body.to_owned()?;
    match admin_to_create {
      CreatingAdmin::Admin(new_admin) => {
        // insert admin into db
        let _ = query_create_admin(&state.pg_pool, &new_admin).await?;
        // success response
        let redirect: FetchApiRedirect = FetchApiRedirect { location: "/manage-admins".to_string() };
        let json_return: String = serde_json::to_string(&redirect)?;
        return Ok(HttpResponse::Created()
                .cookie(cookie)
                .insert_header(("Content-Security-Policy",
                  format!("default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';")
                ))
                .insert_header(("Cache-Control", "no-store, private"))
                .content_type("application/json")
                .body(json_return)
        )
      },
      CreatingAdmin::Error(errors) => {
        let json_return: String = serde_json::to_string(&errors)?;
        return Ok(HttpResponse::BadRequest()
                .cookie(cookie)
                .insert_header(("Content-Security-Policy",
                  format!("default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';")
                ))
                .insert_header(("Cache-Control", "no-store, private"))
                .content_type("application/json")
                .body(json_return))
      },
    }
}


pub async fn edit_admin_submission(body: web::Json<Admin>, path: web::Path<Uuid>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid: String = extract_http_cookie_val("adminarama", &req);

  let referer = extract_http_header("Referer", &req)?;

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: AdminSession  = get_session(&mut valkey_conn, &sid).await?;

  let admin: Admin = get_admin_by_id(&state.pg_pool, session.id).await?;
  let is_super: bool = admin.is_super_admin();

  let is_david_nagy: bool = admin.email == Some("dave@notearama.com".to_string());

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

  // CSRF
  let csrf_cookie: String = extract_http_header("SEASURF", &req)?;

  if csrf_cookie != session.csrf {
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

  let new_csrf: String = generate_random_base64url_safe_string(32);
  session.csrf = new_csrf;

  // Serialize the session struct as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let _: () = valkey_conn.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();

  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/profile");
  cookie.set_same_site(SameSite::Strict);


  let admin_to_edit_id: Uuid = path.into_inner();
  let admin_to_edit: Admin = get_admin_by_id(&state.pg_pool, admin_to_edit_id).await?;

  let admin_to_edit_is_super: bool = admin_to_edit.is_super_admin();

  let admin_to_edit_is_me: bool = admin.id == Some(admin_to_edit_id);

  let update_data: Admin = body.into_inner();

  if admin_to_edit_is_super && is_david_nagy {
    // Edit admin.
    match update_data.validate_all(&state.pg_pool).await? {
      AdminDataVerified::Admin(ad) => {
        let _ = update_admin_profile(&ad, admin_to_edit_id, &state.pg_pool).await?;
        let return_body = FetchApiRedirect { location: referer };
        let json_res = serde_json::to_string(&return_body)?;
        return Ok(HttpResponse::Ok()
                  .cookie(cookie)
                  .insert_header(("Cache-Control", "no-store, private"))
                  .json(json_res)
        );
      },
      AdminDataVerified::Errors(errs) => {
        let json_res = serde_json::to_string(&errs)?;
        return Ok(HttpResponse::BadRequest()
          .cookie(cookie)
          .insert_header(("Cache-Control", "no-store, private"))
          .json(json_res)
        );
      },
    }
  } else if admin_to_edit_is_me {
    // Edit admin.
    match update_data.validate_all(&state.pg_pool).await? {
      AdminDataVerified::Admin(ad) => {
        let _ = update_admin_profile(&ad, admin_to_edit_id, &state.pg_pool).await?;
        let return_body = FetchApiRedirect { location: referer };
        let json_res = serde_json::to_string(&return_body)?;
        return Ok(HttpResponse::Ok()
                  .cookie(cookie)
                  .insert_header(("Cache-Control", "no-store, private"))
                  .json(json_res)
        );
      },
      AdminDataVerified::Errors(errs) => {
        let json_res = serde_json::to_string(&errs)?;
        return Ok(HttpResponse::BadRequest()
          .cookie(cookie)
          .insert_header(("Cache-Control", "no-store, private"))
          .json(json_res)
        );
      },
    }
  } else if !admin_to_edit_is_super {
    // Edit admin.
    match update_data.validate_all(&state.pg_pool).await? {
      AdminDataVerified::Admin(ad) => {
        let _ = update_admin_profile(&ad, admin_to_edit_id, &state.pg_pool).await?;
        let return_body = FetchApiRedirect { location: referer };
        let json_res = serde_json::to_string(&return_body)?;
        return Ok(HttpResponse::Ok()
                  .cookie(cookie)
                  .insert_header(("Cache-Control", "no-store, private"))
                  .json(json_res)
        );
      },
      AdminDataVerified::Errors(errs) => {
        let json_res = serde_json::to_string(&errs)?;
        return Ok(HttpResponse::BadRequest()
          .cookie(cookie)
          .insert_header(("Cache-Control", "no-store, private"))
          .json(json_res)
        );
      },
    }
  } else {
    // This should not happen under normal circumstances.
    return Ok(forbidden(state).await?);
  }
}


pub async fn delete_admin_submission(path_id: web::Path<Uuid>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid: String = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await.unwrap(); // 500 Page
  let mut session: AdminSession = get_session(&mut valkey_conn, &sid).await?; // 500 Page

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

  // Get admin
  let admin: Admin = get_admin_by_id(&state.pg_pool, session.id).await?;

  // Get permission level of admin.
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

  // CSRF
  let csrf_cookie: String = extract_http_header("SEASURF", &req)?;

  if session.csrf != csrf_cookie {
    state.metrics.update_http_400_total();
    return Ok(forbidden(state).await?);
  }

  // Update session struct with new csrf and save to valkey
  let new_csrf: String = generate_random_base64url_safe_string(32);

  session.csrf = new_csrf;

  // Serialize the session struct as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let _: () = valkey_conn.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();
  
  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/admins/profile");
  cookie.set_same_site(SameSite::Strict);


  let admin_to_delete_id: Uuid = path_id.into_inner();
  let admin_to_delete: Admin = get_admin_by_id(&state.pg_pool, admin_to_delete_id).await?;

  if let Some(email) = admin_to_delete.email {
    if email == "dave@notearama.com" {
      state.metrics.update_http_400_total();
      let client_error = ClientError {
        error: "Invalid target for deletion.".to_string(),
        status: StatusCode::BAD_REQUEST.as_u16(),
      };
      let json_res = serde_json::to_string(&client_error)?;
      return Ok(HttpResponse::BadRequest()
        .cookie(cookie)
        .insert_header(("Content-Security-Policy",
          format!("default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';")
        ))
        .insert_header(("Cache-Control", "no-store, private"))
        .content_type("application/json")
        .body(json_res)
      );
    }
  };

  let mut is_another_super: bool = false;

  if let Some(role_id) = admin_to_delete.role_id {
    if role_id == 2 {
      is_another_super = true;
    }
  };

  let mut is_david_nagy: bool = false;
  if let Some(email) = &admin.email {
    if email == "dave@notearama.com" {
      is_david_nagy = true;
    }
  }

  if is_david_nagy {
    // Delete admin
    let _ = delete_admin(&state.pg_pool, admin_to_delete_id).await?;
  } else {
    if is_another_super {
      // Do not delete admin
      state.metrics.update_http_400_total();
      let client_error = ClientError {
        error: "Invalid target for deletion.".to_string(),
        status: StatusCode::BAD_REQUEST.as_u16(),
      };
      let json_res = serde_json::to_string(&client_error)?;
      return Ok(HttpResponse::BadRequest()
        .cookie(cookie)
        .insert_header(("Content-Security-Policy",
          format!("default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';")
        ))
        .insert_header(("Cache-Control", "no-store, private"))
        .content_type("application/json")
        .body(json_res)
      );
    } else {
      // Delete admin
      let _ = delete_admin(&state.pg_pool, admin_to_delete_id).await?;
    }
  }


  let redirect: FetchApiRedirect = FetchApiRedirect { location: "/manage-admins".to_string() };
  let json_return: String = serde_json::to_string(&redirect)?;

  return Ok(HttpResponse::Ok()
        .cookie(cookie)
        .insert_header(("Content-Security-Policy",
          format!("default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';")
        ))
        .insert_header(("Cache-Control", "no-store, private"))
        .content_type("application/json")
        .body(json_return)
  )
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// OAUTH - GOOGLE /////////////////////////////////////////////////////////////////////////////////


pub async fn google_oauth_start_flow(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Obtain sid and save it in flow.
  let sid: String = extract_http_cookie_val("adminarama", &req);

  // Generate values for PKCE and the general OAuth flow.
  let pkce_code_verifier: String = generate_code_verifier();
  let pkce_code_challenge: String = generate_code_challenge(&pkce_code_verifier);
  let nonce: String = generate_code_verifier();
  let oauth_state: String = generate_code_verifier();

  let redirect: String = format!("{}?access_type=online&scope={}&prompt=select_account%20consent&response_type=code&client_id={}&redirect_uri={}&state={}&nonce={}&code_challenge_method=S256&code_challenge={}", *OAUTH_GOOGLE_AUTH_URL, *OAUTH_GOOGLE_SCOPE, *OAUTH_GOOGLE_CLIENT_ID, url_encode(&(*OAUTH_GOOGLE_REDIRECT)), oauth_state, nonce, pkce_code_challenge);

  // Store the Oauth Flow object for this client into Valkey.
  let google_oauth_state: GoogleOAuthState = GoogleOAuthState {
    sid,
    pkce_code_verifier,
    nonce,
    state: oauth_state.clone(),
  };

  // Serialize the session struct as bytes for Valkey
  let json_oauth: String = serde_json::to_string(&google_oauth_state)?;
  let oauth_bytes: &[u8] = &Bytes::from(json_oauth);

  // ERROR PAGE (both)
  let mut connection: redis::aio::MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  // ADD PREFIX TO OAUTH STATE KEY
  let prefixed_state = format!("admin_oauth:{}", oauth_state);
  let _: () = connection.set_ex(prefixed_state, oauth_bytes, 300).await.map_err(|e| format!("{}", e)).unwrap();

  Ok(HttpResponse::Found()
      .append_header(("Location", redirect))
      .finish()
  )
}

pub async fn google_oauth_callback(query: web::Query<GoogleOauthCallback>, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Fetch the oauth flow struct using the state key
  let mut connection: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;

  // ADD PREFIX TO OAUTH STATE KEY
  let prefixed_state = format!("admin_oauth:{}", query.state);
  let rv: std::result::Result<Vec<u8>, redis::RedisError> = connection.get(&prefixed_state).await;
  let rv_bytes = match rv {
    Ok(bytes) => bytes,
    // ERROR PAGE
    Err(_) => return Err(NotearamaWebError::Client(ClientError { error: "Invalid value returned by Google".to_string(), status: StatusCode::BAD_REQUEST.as_u16() })),
  };

  let oauth_flow_str: String = String::from_utf8(rv_bytes)?;
  let oauth_flow: GoogleOAuthState = serde_json::from_str(&oauth_flow_str)?;

  // Confirm that the state returned matches the one for the current flow. This is our CSRF!
  if query.state != oauth_flow.state {
    // ERROR PAGE
    return Err(NotearamaWebError::ActixServer("State returned by Google does not match current flow state.".to_string()));
  }

  // Exchange code with google for access token and id token.
  let response: reqwest::Response = state.http.post(&(*OAUTH_GOOGLE_TOKEN_URL)).json(
    &json!({
        "client_id": *OAUTH_GOOGLE_CLIENT_ID,
        "client_secret": *OAUTH_GOOGLE_SECRET,
        "code": &query.code,
        "redirect_uri": *OAUTH_GOOGLE_REDIRECT,
        "grant_type": "authorization_code",
        "code_verifier": &oauth_flow.pkce_code_verifier,
     })
  ).send().await?;

  if response.status().is_success() {
    let oauth_response: GoogleOAuthResponse = response.json::<GoogleOAuthResponse>().await?;
    println!("Google OAuth Response: {:?}", oauth_response);

    // Verify the openid token signature.
    let claims: Claims = verify_google_id_token(&state.http, &oauth_response.id_token).await?;

    // Validate nonce in claims
    if let Some(nonce) = claims.nonce {
      if nonce != oauth_flow.nonce {
        // ERROR PAGE
        return Err(NotearamaWebError::ActixServer("Nonce value in claims does not match the nonce for this client's flow.".to_string()));
      };
    } else {
      // ERROR PAGE
      return Err(NotearamaWebError::ActixServer("Claims are missing the nonce value used in flow.".to_string()));
    };

    // Obtain the user's info from google userinfo endpoint
    let google_user: crate::utilities::oauth::GoogleUser = get_google_user(&oauth_response, &state.http).await?;

    // Check for existing user in db and return.
    if let Some(gmail) = google_user.email {
      let admin_result = get_admin_by_email(&state.pg_pool, &gmail).await;

      match admin_result {
        Ok(admin) => {
          let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
          let mut session: AdminSession = get_session(&mut valkey_conn, &oauth_flow.sid).await?;

          // Update session struct with new user id and save to valkey
          let new_csrf: String = generate_random_base64url_safe_string(32);

          session.csrf = new_csrf;
          session.id = admin.get_id()?;

          // Serialize the session strcut as bytes for Valkey
          let json_sess: String = serde_json::to_string(&session)?;
          let session_bytes: &[u8] = &Bytes::from(json_sess);

          // ADD PREFIX TO SESSION KEY
          let prefixed_sid = format!("admin_session:{}", oauth_flow.sid);
          let _: () = connection.set(prefixed_sid, session_bytes).await.map_err(|e| format!("{}", e)).unwrap();
        },
        Err(_) => {
          // No such user, return a 401
          return Ok(HttpResponse::Found()
              .append_header(("Location", "/errors/401"))
              .finish()
            )
        },
      }
    } else {
      // ERROR PAGE
      return Err(NotearamaWebError::ActixServer("Insufficient user data returned by Google.".to_string()));
    }

    // Send redirect to client.
    Ok(HttpResponse::Found()
      .append_header(("Location", "/"))
      .finish()
    )

  } else {
      // ERROR PAGE
      return Err(NotearamaWebError::ActixServer("An error occurred while trying to retrieve access token.".to_string()));
  }
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// NOTEBOOK ///////////////////////////////////////////////////////////////////////////////////////


pub async fn featured_update_submission(path: web::Path<Uuid>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid: String = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  // 401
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

  // CSRF
  let csrf_cookie: String = extract_http_header("SEASURF", &req)?;

  if session.csrf != csrf_cookie {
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

  // Update session struct with new csrf and save to valkey
  let new_csrf: String = generate_random_base64url_safe_string(32);

  session.csrf = new_csrf;

  // Serialize the session struct as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let _: () = valkey_conn.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();
  
  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/edit-content/");
  cookie.set_same_site(SameSite::Strict);


  // Flip the feaetured boolean
  let notebook_id = path.into_inner();
  let _ = flip_featured(&state.pg_pool, &notebook_id).await?;

  Ok(HttpResponse::NoContent().cookie(cookie).finish())
}


pub async fn delete_notebook_submission(path: web::Path<Uuid>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid: String = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  // 401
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

  // CSRF
  let csrf_cookie: String = extract_http_header("SEASURF", &req)?;

  // 403
  if session.csrf != csrf_cookie {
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

  // Update session struct with new csrf and save to valkey
  let new_csrf: String = generate_random_base64url_safe_string(32);

  session.csrf = new_csrf;

  // Serialize the session struct as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let _: () = valkey_conn.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();
  
  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/edit-content/");
  cookie.set_same_site(SameSite::Strict);


  let notebook_to_delete_id: Uuid = path.into_inner();

  let user_id: Uuid = delete_notebook(&state.pg_pool, &notebook_to_delete_id).await?;

  let redirect: FetchApiRedirect = FetchApiRedirect { location: format!("/content/{}", user_id) };

  Ok(HttpResponse::Ok().cookie(cookie).json(redirect))
}


pub async fn update_notebook_category(path: web::Path<Uuid>, body: web::Json<CategoryForUpdate>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid: String = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  // 401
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

  // CSRF
  let csrf_cookie: String = extract_http_header("SEASURF", &req)?;

  // 403
  if session.csrf != csrf_cookie {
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

  // Update session struct with new csrf and save to valkey
  let new_csrf: String = generate_random_base64url_safe_string(32);

  session.csrf = new_csrf;

  // Serialize the session struct as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let _: () = valkey_conn.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();
  
  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/edit-content/");
  cookie.set_same_site(SameSite::Strict);

  let notebook_id: Uuid = path.into_inner();
  let category: CategoryForUpdate = body.into_inner();

  let _ = update_notebook_category_query(&state.pg_pool, category.id, &notebook_id).await?;


  Ok(HttpResponse::NoContent().cookie(cookie).finish())
}


pub async fn search_notebooks_by_title(query: web::Query<SearchNotebooksByTitle>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  // 401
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

  let search: SearchNotebooksByTitle  = query.into_inner();
  let search_string = match search.title {
    Some(search_str) => {
      search_str.clone()
    },
    None => { // Return an empty list.
      let no_query_results: Vec<User> = Vec::new();
      return Ok(
        HttpResponse::Ok()
        .json(no_query_results)
      );
    },
  };

  if search_string.len() == 0 {
    let no_query_results: Vec<User> = Vec::new();
    return Ok(
      HttpResponse::Ok()
      .json(no_query_results)
    );
  }

  let notebook_list = query_notebooks_by_title(&state.pg_pool, &search_string).await?;
  // let mut search_results: Vec<NotearamaNotebook> = Vec::new();
  // for notebook in notebook_list {
  //   if let Ok(data) = user.to_search_result() {
  //     search_results.push(data);
  //   } 
  // }

  Ok(HttpResponse::Ok().json(notebook_list))
}


///////////////////////////////////////////////////////////////////////////////////////////////////



// SESSION ////////////////////////////////////////////////////////////////////////////////////////


pub async fn signout(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid: String = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  // Update session user id to 0 which is the default for non-logged in users.
  session.id = Uuid::nil();

  // Serialize the session strcut as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let _: () = valkey_conn.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();

  let return_body = FetchApiRedirect { location: "/".to_string() };
  let json_return = serde_json::to_string(&return_body)?;

  Ok(HttpResponse::Ok()
    .content_type("application/json")
    .body(json_return)
  )
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// SUBMISSIONS ////////////////////////////////////////////////////////////////////////////////////


pub async fn leave_review_submission(path_uuid: web::Path<String>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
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

  let uuid: String = path_uuid.into_inner();
  println!("IN UNLOAD: {}", uuid);
  let mut submissions_tracker: SubmissionsBeingReviewed = get_submissions_tracker(&mut valkey_conn).await?;

  if let Some(hset) = submissions_tracker.map.get_mut(&uuid) {
    // Remove admin id from the set of admins viewing the submission.
    hset.remove(&session.id);

    // If set is now empty, remove the key and set from the HashMap.
    let is_empty: bool = hset.is_empty();
    if is_empty {
      submissions_tracker.map.remove(&uuid);
    }
  }

  // After updating tracker, update tracker in Valkey.
  let json_tracker: String = serde_json::to_string(&submissions_tracker)?;
  let tracker_bytes: &[u8] = &Bytes::from(json_tracker);
  let _:() = valkey_conn.set_ex("admin_submissions_tracker", tracker_bytes, 3600).await?; 

  Ok(HttpResponse::NoContent().finish())
}

pub async fn approve_submission(path_uuid: web::Path<Uuid>, body: web::Json<ApprovalData>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid: String = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  // 401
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

  // CSRF
  let csrf_cookie: String = extract_http_header("SEASURF", &req)?;

  if session.csrf != csrf_cookie {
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

  // Update session struct with new csrf and save to valkey
  let new_csrf: String = generate_random_base64url_safe_string(32);

  session.csrf = new_csrf;

  // Serialize the session struct as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let _: () = valkey_conn.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();
  
  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/submissions/review");
  cookie.set_same_site(SameSite::Strict);


  // Create a notebook from Submission
  let submission_id: Uuid = path_uuid.into_inner();
  let submission: Submission = get_submission(&state.pg_pool, &submission_id).await?;
  let approval_data: ApprovalData = body.into_inner();
  let mut notebook: NotearamaNotebook = submission.to_notebook(approval_data.get_id_owned(), approval_data.get_featured());
  println!("CATEGORY: {}", notebook.get_category_str_ref());
  println!("NOTEBOOK: {:?}", notebook);

  let user_id: Uuid = submission.get_user_id_owned();

  let user: User = get_user_by_id(&state.pg_pool, &user_id).await?;
  let username: &str = user.get_username_ref()?;

  // Get Collections info for sitemap.
  let collections_data_for_sitemap: Option<Vec<CollectionNotebookNoteIds>> = match get_all_ids_to_generate_sitemap_urls_for_collections(&state.pg_pool, &user_id).await {
    Ok(c) => Some(c),
    Err(_) => None,
  };

  // Get notebooks for this user.
  let notes_res = get_all_user_notes_by_user_id(&state.pg_pool, &user_id).await;
  let current_notes = match notes_res {
    Ok(n) => n,
    Err(_) => Vec::new(),
  };

  // Create vec notes for all submitted_notes for submission.
  let submitted_notes: Vec<SubmittedNote> = get_submission_notes(&state.pg_pool, &submission_id).await?;
  let mut notes: Vec<NotearamaNote> = Vec::new();
  for note in submitted_notes {
    if notebook.notebook_url == None {
      let notebook_url = format!("/{}/notebook/{}/note/{}", username, note.get_notebook_id_owned()?, &note.get_note_id_owned()?);
      notebook.notebook_url = Some(notebook_url);
    }
    notes.push(note.to_note(username)?);
  }
  println!("NOTES: {:?}", notes);

  // TABLES: notebooks, notes.
  // Do transaction for creating the Notebook and Notes
  let _ = create_notebook_with_notes(&state, &notebook, &notes).await?;

  for note in current_notes {
    notes.push(note);
  }

  // Generate a new sitemap no matter what.
  let urlset: String = Sitemap::new_urlset(username, &notes, collections_data_for_sitemap)?;
  let now: NaiveDateTime = Utc::now().naive_utc();
  let sitemap: Sitemap = Sitemap {
    user_id: Some(user_id.clone()),
    sitemap: Some(urlset.clone()),
    last_updated: Some(now.clone()),
  };

  // TABLE: sitemaps
  let _ = create_or_update_user_sitemap_entry(&state.pg_pool, &sitemap).await?;

  // TABLE: users
  // Create a sitemap for the sitemapindex for this user OR update <lastmod>
  let user_sitemap: String = user.create_sitemap(Some(now))?;
  let _ = update_sitemap_on_user(&state.pg_pool, &user_id, &user_sitemap).await?;

  //let sitemap: String = Sitemap::new(&notes)?;
  println!("SITEMAP: {}", urlset);

  // TABLE: sitemapindex.
  // Regenerate sitemapindex.
  let user_sitemaps: Vec<String> = get_all_user_sitemaps(&state.pg_pool).await?;
  let new_sitemapindex: String = generate_sitemapindex(&user_sitemaps)?;
  let _ = update_sitemapindex(&state.pg_pool, &new_sitemapindex).await?;

  // TABLE: users
  // If user is not a Publisher, upgrade their role.
  let _ = update_user_role(&state.pg_pool, &user_id, 2).await?;


  // TABLES: submissions, submitted_notes
  // Delete submission and submitted_notes.
  let _ = delete_submission(&state.pg_pool, &submission_id).await?;

  Ok(HttpResponse::Created().cookie(cookie).finish())
}

pub async fn reject_submission(path_uuid: web::Path<Uuid>, _body: web::Json<SubmissionRejection>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid: String = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  // 401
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

  // CSRF
  let csrf_cookie: String = extract_http_header("SEASURF", &req)?;

  if session.csrf != csrf_cookie {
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

  // Update session struct with new csrf and save to valkey
  let new_csrf: String = generate_random_base64url_safe_string(32);

  session.csrf = new_csrf;

  // Serialize the session struct as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let _: () = valkey_conn.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();
  
  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/submissions/review");
  cookie.set_same_site(SameSite::Strict);
  
  
  
  let notebook_to_reject_uuid: Uuid = path_uuid.into_inner();

  let submission: Submission = get_submission(&state.pg_pool, &notebook_to_reject_uuid).await?;
  let _user_id: Uuid = submission.get_user_id_owned();

  // Query to delete submission
  match delete_submission(&state.pg_pool, &notebook_to_reject_uuid).await {
    Ok(_) => {
      // // Send a rejection email.
      // let user: User = get_user_by_id(&state.pg_pool, &user_id).await?;
      // let submission_title = body.into_inner().get_title()?;

      // let sender: Sender = Sender::new("Notearama", "customer.support@notearama.com");
      // let recipient: Recipient = Recipient::new(&format!("{} {}", user.get_first_name_ref(), user.get_last_name_ref()), user.get_email_ref());

      // let mut ctx: tera::Context = tera::Context::new();
      // ctx.insert("title", &submission_title);

      // let html: String = match state.tera.render("email-submission-reject.html", &ctx) {
      //   Ok(r) => r,
      //   Err(e) => {
      //     println!("NANI: {}", e.to_string());
      //     // Increment the HTTP 500 counter
      //     state.metrics.update_http_500_total();
      //     return Err(NotearamaWebError::Client( ClientError { error: "Server error. Please try again later.".to_string(), status: StatusCode::INTERNAL_SERVER_ERROR.as_u16() }));
      //   },
      // };

      // let brevo_body = BrevoEmail {
      //   sender,
      //   to: vec![recipient],
      //   subject: format!("Rejection Notice for Submission: {}", submission_title),
      //   html,
      // };

      // // Send email body to Brevo.
      // let _ = brevo_body.send(&state.http).await;


      return Ok(HttpResponse::NoContent()
        .cookie(cookie)
        .finish()
      );
    },
    Err(_) => {
      return Ok(HttpResponse::InternalServerError()
        .cookie(cookie)
        .finish()
      );
    },
  }
}



///////////////////////////////////////////////////////////////////////////////////////////////////


// USERS //////////////////////////////////////////////////////////////////////////////////////////


pub async fn create_user_submission(body: web::Json<User>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  // 401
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

  // CSRF
  let csrf_token = extract_http_header("SEASURF", &req)?;

  // 403
  if session.csrf != csrf_token {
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

  // Update session struct with new csrf and save to valkey
  let new_csrf: String = generate_random_base64url_safe_string(32);

  session.csrf = new_csrf;

  // Serialize the session struct as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let _: () = valkey_conn.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();
  
  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/users/create");
  cookie.set_same_site(SameSite::Strict);

  let user_data = body.into_inner();
  match user_data.validate_user_for_create(&state.pg_pool)? {
    UserDataVerified::Errors(errors) => {
      // let json_res = serde_json::to_string(&errors)?;
      return Ok(
        HttpResponse::BadRequest()
          .cookie(cookie)
          .insert_header(("Cache-Control", "no-store, private"))
          .json(errors)
      );
    },
    UserDataVerified::User(mut user) => {
      // create new user
      let _ = query_create_user(&state.pg_pool, &mut user).await?;
      let client_redirect = FetchApiRedirect { location: "/manage-users".to_string() };
      // let json_res = serde_json::to_string(&client_redirect)?;
      return Ok(
        HttpResponse::Created()
          .cookie(cookie)
          .insert_header(("Cache-Control", "no-store, private"))
          .json(client_redirect)
      );
    },
  }
}


pub async fn search_users_by_email(query: web::Query<SearchUserByEmail>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  // 401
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

  let search: SearchUserByEmail = query.into_inner();
  let search_string = match search.email {
    Some(search_str) => {
      search_str.clone()
    },
    None => { // Return an empty list.
      let no_query_results: Vec<User> = Vec::new();
      return Ok(
        HttpResponse::Ok()
        .json(no_query_results)
      );
    },
  };

  if search_string.len() == 0 {
    let no_query_results: Vec<User> = Vec::new();
    return Ok(
      HttpResponse::Ok()
      .json(no_query_results)
    );
  }

  let users_list: Vec<User> = query_users_by_email(&state.pg_pool, &search_string).await?;
  let mut search_results: Vec<UserSearchResult> = Vec::new();
  for user in users_list {
    if let Ok(data) = user.to_search_result() {
      search_results.push(data);
    } 
  }

  Ok(HttpResponse::Ok()
      .json(search_results)
  )
}


pub async fn delete_user_submission(uuid: web::Path<Uuid>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid: String = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  // 401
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

  // CSRF
  let csrf_cookie: String = extract_http_header("SEASURF", &req)?;

  if session.csrf != csrf_cookie {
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

  // Update session struct with new csrf and save to valkey
  let new_csrf: String = generate_random_base64url_safe_string(32);

  session.csrf = new_csrf;

  // Serialize the session struct as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let _: () = valkey_conn.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();
  
  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/users/profile");
  cookie.set_same_site(SameSite::Strict);

  let id: Uuid = uuid.into_inner();
  let _ = delete_user(&state.pg_pool, &id).await?;

  let redirect: FetchApiRedirect = FetchApiRedirect { location: "/manage-users".to_string() };
  let json_return: String = serde_json::to_string(&redirect)?;

  return Ok(HttpResponse::Ok()
        .cookie(cookie)
        .insert_header(("Content-Security-Policy",
          format!("default-src 'self'; script-src 'self'; style-src 'self' https://*.s3.amazonaws.com https://*.s3.*.amazonaws.com; font-src 'self'; img-src 'self';")
        ))
        .insert_header(("Cache-Control", "no-store, private"))
        .content_type("application/json")
        .body(json_return))
}


pub async fn edit_user_submission(uuid: web::Path<Uuid>, body: Json<User>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {  
  let sid: String = extract_http_cookie_val("adminarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: AdminSession = get_session(&mut valkey_conn, &sid).await?;

  // 401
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

  // CSRF
  let csrf_cookie: String = extract_http_header("SEASURF", &req)?;

  if session.csrf != csrf_cookie {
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

  // Update session struct with new csrf and save to valkey
  let new_csrf: String = generate_random_base64url_safe_string(32);

  session.csrf = new_csrf;

  // Serialize the session struct as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let _: () = valkey_conn.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();
  
  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/users/profile");
  cookie.set_same_site(SameSite::Strict);

  let user_data: User = body.into_inner();
  match user_data.validate_user_for_edit(&state.pg_pool).await? {
    UserDataVerifiedEdit::User(edit_data) => {
        let id: Uuid = uuid.into_inner();
        // Perform edit
        let _ = update_user_profile(&edit_data, id, &state.pg_pool).await?;
        let referer: String = extract_http_header("Referer", &req)?;
        let redirect: FetchApiRedirect = FetchApiRedirect { location: referer };
        return Ok(
          HttpResponse::Ok()
          .cookie(cookie)
          .json(redirect)
        );
    },
    UserDataVerifiedEdit::Errors(e) => {
      return Ok(
        HttpResponse::BadRequest()
        .cookie(cookie)
        .json(e)
      );
    },
  }
}


///////////////////////////////////////////////////////////////////////////////////////////////////