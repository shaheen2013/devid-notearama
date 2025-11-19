use actix_web::{cookie::{Cookie, SameSite}, http::StatusCode, web::{self, Json}, HttpRequest, HttpResponse};
use bytes::Bytes;
use evernote::note_store::{NoteFilter, NotesMetadataList, NotesMetadataResultSpec};
use redis::aio::MultiplexedConnection;
use redis::AsyncCommands;
use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

use crate::{
  config_env::{NOTEARAMA_SALT_STRING, OAUTH_GOOGLE_AUTH_URL, OAUTH_GOOGLE_CLIENT_ID, OAUTH_GOOGLE_REDIRECT, OAUTH_GOOGLE_SCOPE, OAUTH_GOOGLE_SECRET, OAUTH_GOOGLE_TOKEN_URL}, data::{
    BrevoEmail, ForgotPassword, ProfileData, Recipient, ResetPassword, Sender, VerifyEmailCode
  }, db::{
    model::{NewUser, SubmissionQueryResponses, User},
    query::{create_evernote_submission, create_new_ev_token, create_new_user, create_new_user_oauth, delete_ev_token, get_ev_token, get_user_by_email, get_user_by_id, get_user_submissions, update_user_password, update_user_profile, verify_user_email}}, error::NotearamaWebError, middleware::cookies::extract_http_cookie_val, state::AppState, utilities::{
      auth::verify_password,
      client::{ClientError, FetchApiRedirect},
      evernote::{NotearamaNoteStoreSyncClient, NotebookForList},
      headers::extract_http_header,
      oauth::{generate_code_challenge, generate_code_verifier, generate_public_id, generate_random_base64url_safe_string, get_ev_oauth_flow, get_google_user, request_temparary_token, url_encode, verify_google_id_token, Claims, EvernoteAccessToken, EvernoteOauth1aCallbackRequest, EvernoteOauth1aFlow, EvernoteOauth1aTempTokenResponse, GoogleOAuthResponse, GoogleOAuthState, GoogleOauthCallback, SessionUser},
      redis_utils::{expire_key, get_session},
      session::SignupBody,
      validations::{validate_email, validate_password}
    }
};


// STRUCTS ////////////////////////////////////////////////////////////////////////////////////////


///////////////////////////////////////////////////////////////////////////////////////////////////


// EMAIL //////////////////////////////////////////////////////////////////////////////////////////


pub async fn send_email_verification_link(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get session id from cookie.
  let sid: String = extract_http_cookie_val("sidarama", &req);
  // Get CSRF Token from cookie.
  let csrf_cookie: String = extract_http_header("SEASURF", &req)?;

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  // Confirm CSRF token.
  if csrf_cookie != session.csrf {
    // This should never be hit for a logged in user.
    eprintln!("Invalid CSRF Token received from session with user id: {}", &session.id);
    state.metrics.update_http_400_total();
    return Err(NotearamaWebError::Client( ClientError { error: "Invalid Credentials".to_string(), status: StatusCode::UNAUTHORIZED.as_u16() } ));
  }

  // Generate new CSRF token and save to session.
  // Update session struct with new user id and save to valkey
  let new_csrf: String = generate_random_base64url_safe_string(32);
  session.csrf = new_csrf;

  // Serialize the session struct as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let mut connection: redis::aio::MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let _: () = connection.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();

  // If user with email exists, send email.
  let user_res = get_user_by_id(&state.pg_pool, &session.id).await;

  let mut ctx: tera::Context = tera::Context::new();

  if let Ok(user) = user_res {
    // Send a password reset email.
    let verification_code = generate_random_base64url_safe_string(64);
    let verification_url = format!("http://localhost:6001/email-verify?code={}", &verification_code);
    ctx.insert("verification_url", &verification_url);

    let html: String = match state.tera.render("email-verify.html", &ctx) {
      Ok(r) => r,
      Err(_) => {
        // Increment the HTTP 500 counter
        state.metrics.update_http_500_total();
        return Err(NotearamaWebError::Client( ClientError { error: "Server error. Please try again later.".to_string(), status: StatusCode::INTERNAL_SERVER_ERROR.as_u16() }));
      },
    };

    let sender = Sender::new("Notearama", "tech.support@notearama.com");
    let recipient = Recipient::new(&format!("{} {}", user.get_first_name_ref(), user.get_last_name_ref()), user.get_email_ref());

    let brevo_body = BrevoEmail {
      sender,
      to: vec![recipient],
      subject: "Notearama Email Verification".to_string(),
      html,
    };

    // Send email body to Brevo.
    let response = brevo_body.send(&state.http).await;

    match response {
      Ok(_) => {
        // Store the code in valkey with user email.
        let _: () = connection.set_ex(verification_code, user.email.clone(),  86400).await.map_err(|e| format!("{}", e)).unwrap();
        // Store a key with user email for the profile page checks.
        let _: () = connection.set_ex(format!("verify/{}", user.get_email_ref()), "",  86400).await.map_err(|e| format!("{}", e)).unwrap();
      },
      Err(e) => {
        eprintln!("BREVO ERR: {}", e);
        state.metrics.update_http_500_total();
        return Err(NotearamaWebError::Client( ClientError { error: "Server error. Please try again later.".to_string(), status: StatusCode::INTERNAL_SERVER_ERROR.as_u16() }));
      }
    }
  } else {
    state.metrics.update_http_500_total();    
    return Err(NotearamaWebError::Client( ClientError { error: "Server error. Please try again later.".to_string(), status: StatusCode::INTERNAL_SERVER_ERROR.as_u16() }));
  }

  let return_body:FetchApiRedirect  = FetchApiRedirect { location: "/profile".to_string() };
  let json_return: String = serde_json::to_string(&return_body)?;

  Ok(HttpResponse::Accepted()
    .content_type("application/json")
    .body(json_return)
  )
}

pub async fn verify_email(query: web::Query<VerifyEmailCode>, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let verification_code = match query.code.as_ref() {
    Some(c) => c.clone(),
    None => "_".to_string(),
  };

  if verification_code == "_" {
    return Ok(
      HttpResponse::Found()
      .append_header(("Location", "/errors/401"))
      .finish()
    );
  };

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let email_to_verify_res: Result<String, redis::RedisError> = valkey_conn.get(&verification_code).await;

  let email_to_verify: String = match email_to_verify_res {
    Ok(email) => email,
    Err(_) => {
      return Ok(HttpResponse::Found()
        .append_header(("Location", "/errors/404"))
        .finish()
      );
    },
  };

  let user: User = get_user_by_email(&state.pg_pool, &email_to_verify).await?;

  let rows_affected: u64 = verify_user_email(&state.pg_pool, user.get_email_ref()).await?;

  if rows_affected == 1 {
    // Remove keys from Valkey
    let _ = expire_key(&mut valkey_conn, &verification_code).await?;
    let _ = expire_key(&mut valkey_conn, &format!("verify/{}", &email_to_verify)).await?;

    return Ok(HttpResponse::Found()
      .append_header(("Location", "/email-verified"))
      .finish()
    );
  } else {
    return Ok(HttpResponse::Found()
      .append_header(("Location", "/errors/404"))
      .finish()
    );
  }
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// EVERNOTE ///////////////////////////////////////////////////////////////////////////////////////


pub async fn evernote_submit_notebooks(body: Json<Vec<NotebookForList>>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {  
  // Get user session.
  let sid: String = extract_http_cookie_val("sidarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  if session.id == Uuid::nil() {
    return Ok(HttpResponse::Unauthorized().finish());
  }

  let user: User = get_user_by_id(&state.pg_pool, &session.id).await?;
  
  // Query for the user's current submissions
  let submissions: SubmissionQueryResponses = get_user_submissions(&state.pg_pool, &user.get_id_owned()).await?;

  // Adjust the number of 'remaining' submissions the user has based on current submissions.
  let remaining: i8 = 10 - submissions.submissions.len() as i8;


  // Has user submitted more than their remaining allotement of submissions?
  if body.len() as i8 > remaining {
    return Err(NotearamaWebError::Client( ClientError { error: format!("User only has {} remaining submissions.", remaining), status: StatusCode::BAD_REQUEST.as_u16() } ));
  }

  // Parse JSON body into struct
  let notebooks: Vec<NotebookForList> = body.into_inner();

  if let Some(ev_token) = &session.access_tokens.evernote {
    // Create a client for the Evernote api.
    let mut evernote_client: NotearamaNoteStoreSyncClient = NotearamaNoteStoreSyncClient::new(&ev_token.oauth_token, &ev_token.edam_note_store_url);

    // Prepare our query filters for Evernote.
    let mut filter: NoteFilter = NoteFilter {
        order: Some(0),
        ascending: Some(true),
        words: None,
        notebook_guid: None,
        tag_guids: None,
        time_zone: None,
        inactive: Some(false),
        emphasized: None,
        include_all_readable_notebooks: Some(false),
        include_all_readable_workspaces: Some(false),
        context: None,
        raw_words: None,
        search_context_bytes: None,
    };

    let result_spec: NotesMetadataResultSpec = NotesMetadataResultSpec {
        include_title: Some(true),
        include_content_length: Some(false),
        include_created: Some(true),
        include_updated: Some(true),
        include_deleted: Some(true),
        include_update_sequence_num: Some(false),
        include_notebook_guid: Some(false),
        include_tag_guids: Some(false),
        include_largest_resource_mime: Some(false),
        include_largest_resource_size: Some(false),
        include_attributes: Some(false),
    };

    // loop over vector
    for notebook in notebooks {
      // Use guid to fetch the notes metadata for the notebook.
      filter.notebook_guid = Some(notebook.guid.clone());

      let notes_metadata: NotesMetadataList = evernote_client.find_notes_metadata(&state.http, filter.clone(), 0, 100, result_spec.clone()).await?;

      // Create a new notebook in submissions
      let _submission_res = create_evernote_submission(&mut evernote_client, &state, &notebook, &notes_metadata, &user).await?;
    }

  }

  let redirect = FetchApiRedirect { location: "/submissions".to_string() };
  let json_body: String = serde_json::to_string(&redirect)?;
  Ok(HttpResponse::Created()
      .body(json_body)

  )
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// OAUTH - EVERNOTE ///////////////////////////////////////////////////////////////////////////////


pub async fn evernote_oauth_start_flow(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session.
  let sid: String = extract_http_cookie_val("sidarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  // Get the user by email
  let user_res = get_user_by_id(&state.pg_pool, &session.id).await;

  let user = match user_res {
    Ok(u) => u,
    Err(_) => {
      return Err(NotearamaWebError::Client( ClientError { error: "Invalid credentials.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() } ));
    },
  };

  // Check to see if user has a valid token for evernote api.
  if let Some(ev_token) = &session.access_tokens.evernote {
    let sys_time = SystemTime::now();
    let now = sys_time.duration_since(UNIX_EPOCH)?;
    
    // If expired or less than 30 minutes before expiry, request another token.
    if now.as_millis() as i64 > (ev_token.edam_expires - 1800000) { 
      // Send request to db and delete token.
      delete_ev_token(&state.pg_pool, &session.id).await?;
      // Remove token from session.
      session.access_tokens.evernote = None;

      // Go through the flow by dropping off the end of this block...
    } else {
      // If valid token, forward user to submissions.

      // Set user boolean for accessing the notebook list on redirect.
      session.protected.notebooks_list = true;

      let json_sess: String = serde_json::to_string(&session)?;
      let session_bytes: &[u8] = &Bytes::from(json_sess);

      let _: () = valkey_conn.set(&sid, session_bytes).await.map_err(|e| format!("{}", e)).unwrap();

      return Ok(HttpResponse::Found()
          .append_header(("Location", "/submissions"))
          .finish()
      );
    }
  } else {
    // Fetch user's Evernote access token from database.
    let evernote_token_res = get_ev_token(&state.pg_pool, &user.get_id_owned()).await;
    if let Ok(ev_token) = evernote_token_res {
      let sys_time = SystemTime::now();
      let now = sys_time.duration_since(UNIX_EPOCH)?;
      
      // If expired or less than 30 minutes before expiry, request another token.
      if now.as_millis() as i64 > (ev_token.edam_expires - 1800000) { 
        // Send request to db and delete token.
        delete_ev_token(&state.pg_pool, &session.id).await?;
        // Go through the flow by dropping off the end of this block...
      } else {
        // If valid token, forward user to submissions.

        session.access_tokens.evernote = Some(ev_token);  
        // Set user boolean for accessing the notebook list on redirect.
        session.protected.notebooks_list = true;

        let json_sess: String = serde_json::to_string(&session)?;
        let session_bytes: &[u8] = &Bytes::from(json_sess);

        let _: () = valkey_conn.set(&sid, session_bytes).await.map_err(|e| format!("{}", e)).unwrap();

        return Ok(HttpResponse::Found()
            .append_header(("Location", "/submissions"))
            .finish()
        );
      }   
    }
  }

  // Obtain temporary token
  let token_res_str: String = request_temparary_token(&state.http).await?;
  let token_res: EvernoteOauth1aTempTokenResponse = serde_urlencoded::from_str(&token_res_str)?;

  let evernote_oauth_flow: EvernoteOauth1aFlow = token_res.generate_ev_oauth_flow_obj()?;

  // Generate the authorization url for the client redirect.
  let authorization_url: String = evernote_oauth_flow.generate_auth_url();

  // Save Evernote OAuth flow object to valkey cache.
  let json_oauth: String = serde_json::to_string(&evernote_oauth_flow)?;
  let oauth_bytes: &[u8] = &Bytes::from(json_oauth);

  let _: () = valkey_conn.set_ex(&evernote_oauth_flow.oauth_token, oauth_bytes, 300).await.map_err(|e| format!("{}", e)).unwrap();

  Ok(HttpResponse::Found()
      .append_header(("Location", authorization_url.as_str()))
      .finish()
    )
}


pub async fn evernote_oauth_callback(query: web::Query<EvernoteOauth1aCallbackRequest>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {

  if query.oauth_verifier.is_none() {
    // Should not happen...
    return Err(NotearamaWebError::ActixServer("Client did not grant Notearama access to the Evernote API. ".to_string()));
  }


  if let Some(ot) = &query.oauth_token {
    let sid: String = extract_http_cookie_val("sidarama", &req);

    let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
    let mut session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

    // Use the oath_token from the evernote callback request to query for the flow object.
    let evernote_oath_flow: EvernoteOauth1aFlow = get_ev_oauth_flow(&mut valkey_conn, ot).await?;

    // Request an access token
    let max_retries: u8 = 5;
    let mut current_attempt: u8 = 0;

    for _ in 0..max_retries { // Evernote API is a little 'flaky'...
      current_attempt += 1;
      match query.request_access_token(&state.http, &evernote_oath_flow.oauth_token_secret).await {
        Ok(ev_access_token_obj) => {
          //let ev_access_token = ev_access_token_obj.to_access_token();

          match ev_access_token_obj.to_access_token() {
            Ok(ev_access_token) => {
            // Store access token in db
            create_new_ev_token(&state.pg_pool, &ev_access_token, &session.id).await?;

            // Add token to session.
            session.access_tokens.evernote = Some(ev_access_token);

            // Set user boolean for accessing the notebook list on redirect.
            session.protected.notebooks_list = true;

            let json_sess: String = serde_json::to_string(&session)?;
            let session_bytes: &[u8] = &Bytes::from(json_sess);

            let _: () = valkey_conn.set(&sid, session_bytes).await.map_err(|e| format!("{}", e)).unwrap();

            return Ok(HttpResponse::Found()
                .append_header(("Location", "/submissions"))
                .finish()
            )
            },
            Err(_) => {
              continue;
            },
          }
          // // Store access token in db
          // create_new_ev_token(&state.pg_pool, &ev_access_token, &session.id).await?;

          // // Add token to session.
          // session.access_tokens.evernote = Some(ev_access_token);

          // // Set user boolean for accessing the notebook list on redirect.
          // session.protected.notebooks_list = true;

          // let json_sess: String = serde_json::to_string(&session)?;
          // let session_bytes: &[u8] = &Bytes::from(json_sess);

          // let _: () = valkey_conn.set(&sid, session_bytes).await.map_err(|e| format!("{}", e)).unwrap();

          // return Ok(HttpResponse::Found()
          //     .append_header(("Location", "/submissions"))
          //     .finish()
          // )
        },
        Err(_) => {
          if current_attempt == max_retries {
            return Err(NotearamaWebError::ActixServer("Evernote is returning an error instead of the access token.".to_string()));
          } else {
            continue;
          }
        },
      }
    }
    // Should not happen.
    return Err(NotearamaWebError::ActixServer("Evernote did not return a valid oauth_token with callback request.".to_string()));
  } else {
    return Err(NotearamaWebError::ActixServer("Evernote did not return a valid oauth_token with callback request.".to_string()));
  }
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// OAUTH - GOOGLE /////////////////////////////////////////////////////////////////////////////////


pub async fn google_oauth_start_flow(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Obtain sid and save it in flow.
  let sid: String = extract_http_cookie_val("sidarama", &req);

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
  let _: () = connection.set_ex(oauth_state, oauth_bytes, 300).await.map_err(|e| format!("{}", e)).unwrap();

  Ok(HttpResponse::Found()
      .append_header(("Location", redirect))
      .finish()
  )
}

pub async fn google_oauth_callback(query: web::Query<GoogleOauthCallback>, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Fetch the oauth flow struct using the state key
  let mut connection: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;

  // If a key of the state value is stored, we shall accept the returned state as valid.
  let rv: std::result::Result<Vec<u8>, redis::RedisError> = connection.get(&query.state).await;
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
      let user_result = get_user_by_email(&state.pg_pool, &gmail).await;

      match user_result {
        Ok(user) => {
          println!("Found User: {}", user.get_first_name_ref());
          let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
          let mut session: SessionUser = get_session(&mut valkey_conn, &oauth_flow.sid).await?;

          // Update session struct with new user id and save to valkey
          let new_csrf: String = generate_random_base64url_safe_string(32);

          session.csrf = new_csrf;
          session.id = user.get_id_owned();

          // Serialize the session strcut as bytes for Valkey
          let json_sess: String = serde_json::to_string(&session)?;
          let session_bytes: &[u8] = &Bytes::from(json_sess);

          let _: () = connection.set(oauth_flow.sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();
        },
        // If no user registered, create a new user.
        Err(sqlx::Error::RowNotFound) => {
          println!("RowNotFound");

          // Obtain user first name from Google.
          let new_user_fn = match google_user.given_name {
            Some(given) => given,
            None => "_".to_string(),
          };

          // If a first name is not given, that's a problem.
          if new_user_fn == "_" {
            // ERROR PAGE
            return Err(NotearamaWebError::ActixServer("Insufficient user data returned by Google. Please try again later.".to_string()));
          }

          // Obtain user last name from Google.
          let new_user_ln = match google_user.family_name {
            Some(family) => family,
            None => "_".to_string(),
          };

          // Pass the new user values as a struct to the create function.
          let new_uuid = Uuid::new_v4();
          let new_user: NewUser = NewUser {
            id: new_uuid,
            username: generate_public_id(&new_uuid, &(*NOTEARAMA_SALT_STRING)), // -> generate_public_id
            email: gmail,
            email_verified: true,
            password: "OAuth".to_string(),
            role_id: 1,
            first_name: new_user_fn,
            last_name: if new_user_ln != "_" { Some(new_user_ln) } else { None },
          };

          let new_user_id: Uuid = create_new_user_oauth(&state.pg_pool, &new_user).await?;

          let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
          let mut session: SessionUser = get_session(&mut valkey_conn, &oauth_flow.sid).await?;

          // Replace csrf token for the current session.
          let new_csrf: String = generate_random_base64url_safe_string(32);
          session.csrf = new_csrf;

          // Update session struct with user id and save to valkey, indicating login.
          session.id = new_user_id;

          // Serialize the session strcut as bytes for Valkey
          let json_sess: String = serde_json::to_string(&session)?;
          let session_bytes: &[u8] = &Bytes::from(json_sess);

          let user: User = get_user_by_id(&state.pg_pool, &new_user_id).await?;

          let _: () = connection.set(oauth_flow.sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();

          let ctx: tera::Context = tera::Context::new();

          let sender = Sender::new("Notearama", "tech.support@notearama.com");
          let recipient = Recipient::new(&format!("{} {}", user.get_first_name_ref(), user.get_last_name_ref()), user.get_email_ref());

          let html: String = match state.tera.render("email-welcome.html", &ctx) {
            Ok(r) => r,
            Err(e) => {
              // Increment the HTTP 500 counter
              state.metrics.update_http_500_total();
              return Err(e.into())
            },
          };

          let brevo_body: BrevoEmail = BrevoEmail {
            sender,
            to: vec![recipient],
            subject: "Welcome to Notearama".to_string(),
            html,
          };

          let response = brevo_body.send(&state.http).await;

          if response.is_err() {
            eprintln!("Failed to send welcome email to new user with email address: {}", user.get_email_ref());
          }
        },
        Err(e) => {
          // ERROR PAGE
          return Err(NotearamaWebError::ActixServer(e.to_string()));
        },
      }
    } else {
      // ERROR PAGE
      return Err(NotearamaWebError::ActixServer("Insufficient user data returned by Google.".to_string()));
    }

    // Send redirect to client.
    Ok(HttpResponse::Found()
      .append_header(("Location", "/featured"))
      .finish()
    )

  } else {
      // ERROR PAGE
      println!("BAD RESPONSE: {:?}", response);
      return Err(NotearamaWebError::ActixServer("An error occurred while trying to retrieve access token.".to_string()));
  }
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// PASSWORD ///////////////////////////////////////////////////////////////////////////////////////


pub async fn pass_reset_email_request_submission(body: Json<ForgotPassword>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get session id from cookie.
  let sid: String = extract_http_cookie_val("sidarama", &req);
  // Get CSRF Token from cookie.
  let csrf_cookie: String = extract_http_header("SEASURF", &req)?;

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  // Confirm CSRF token.
  if csrf_cookie != session.csrf {
    println!("Invalid CSRF Token received from session with id: {}", &session.id);
    return Err(NotearamaWebError::ActixServer("".to_string()));
  }

  // Generate new CSRF token and save to session.
  // Update session struct with new user id and save to valkey
  let new_csrf: String = generate_random_base64url_safe_string(32);
  session.csrf = new_csrf;

  // Serialize the session struct as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let mut connection: redis::aio::MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let _: () = connection.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();

  // If user with email exists, send email.
  let user_res = get_user_by_email(&state.pg_pool, &body.email).await;

  let mut ctx: tera::Context = tera::Context::new();

  if let Ok(user) = user_res {
    // Send a password reset email.
    let reset_code = generate_random_base64url_safe_string(64);
    let reset_url = format!("http://localhost:6001/password-reset?code={}", &reset_code);
    ctx.insert("reset_url", &reset_url);

    let html: String = match state.tera.render("email-link.html", &ctx) {
      Ok(r) => r,
      Err(e) => {
        // Increment the HTTP 500 counter
        state.metrics.update_http_500_total();
        return Err(e.into())
      },
    };

    let sender = Sender::new("Notearama", "tech.support@notearama.com");
    let recipient = Recipient::new(&format!("{} {}", user.get_first_name_ref(), user.get_last_name_ref()), user.get_email_ref());

    let brevo_body = BrevoEmail {
      sender,
      to: vec![recipient],
      subject: "Notearama Password Reset".to_string(),
      html,
    };


    let response = brevo_body.send(&state.http).await;

    match response {
      Ok(_) => {
        eprintln!("BREVO SUCCESS FD2");
        // Now that we know the email has been sent,
        // we can add the ephemeral token to the session so user can view the confirmation page.

        // Add permission to session for confirmation page.
        session.protected.pass_reset_sent = true;
        let json_sess: String = serde_json::to_string(&session)?;
        let session_bytes: &[u8] = &Bytes::from(json_sess);

        let mut connection: redis::aio::MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
        let _: () = connection.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();

        // Store the code in valkey with user email.
        let _: () = connection.set(reset_code, body.email.clone()).await.map_err(|e| format!("{}", e)).unwrap();
      },
      Err(e) => {
        eprintln!("BREVO ERR FD2: {}", e);
        return Ok(HttpResponse::InternalServerError().body("Internal Server Error"));
      }
    }
  };

  let return_body:FetchApiRedirect  = FetchApiRedirect { location: "/reset-sent".to_string() };
  let json_return: String = serde_json::to_string(&return_body)?;

  Ok(HttpResponse::Accepted()
    .content_type("application/json")
    .body(json_return)
  )
}


// PATCH
pub async fn reset_pass_submission(body: Json<ResetPassword>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let csrf_token: String = extract_http_header("SEASURF", &req)?;

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  // Update session struct with new CSRF token.
  let new_csrf: String = generate_random_base64url_safe_string(32);

  // Save current csrf for test.
  let csrf_for_test: String = session.csrf.clone();

  session.csrf = new_csrf;

  // Serialize the session struct as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  // Save the new CSRF token to session before validation as the token has been used either way.
  let mut connection: redis::aio::MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let _: () = connection.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();

  if csrf_token != csrf_for_test {
    return Ok(HttpResponse::Forbidden()
        .json("Invalid CSRF token"));
  }

  eprintln!("ERR USER EMAIL: {}", body.email);
  let num_rows: u64 = update_user_password(&state.pg_pool, &body.email, &body.password).await?;

  if num_rows == 1 {
    let return_body = FetchApiRedirect { location: "/reset-pass-succeeded".to_string() };
    let json_return = serde_json::to_string(&return_body)?;

    // Add ephemeral permission to user session.
    session.protected.pass_reset_success = true;

    // Serialize the session struct as bytes for Valkey
    let json_sess: String = serde_json::to_string(&session)?;
    let session_bytes: &[u8] = &Bytes::from(json_sess);

    let mut connection: redis::aio::MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
    let _: () = connection.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();

    // Expire the reset code.
    let _ = expire_key(&mut connection, &body.code).await?;

    Ok(HttpResponse::Ok()
      .content_type("application/json")
      .body(json_return)
    )
  } else {
    return Err(NotearamaWebError::ActixServer("Password reset attempted. No rows were affected.".to_string()));
  }
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// SESSION ////////////////////////////////////////////////////////////////////////////////////////


pub async fn login_submit(body: web::Json<SignupBody>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get user session.
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let csrf_cookie: String = extract_http_header("SEASURF", &req)?;

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  // Confirm CSRF token.
  if csrf_cookie != session.csrf {
    return Ok(HttpResponse::Forbidden()
            .json("Invalid CSRF token"));
  }

  // Get the user by email
  let user_res = get_user_by_email(&state.pg_pool, &body.email).await;

  let user = match user_res {
    Ok(u) => u,
    Err(_) => {
      return Err(NotearamaWebError::Client( ClientError { error: "Invalid credentials.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() } ));
    },
  };

  // If user has only logged in using OAuth, they will not have a password.
  if user.password == Some("OAuth".to_string()) {
    return Err(NotearamaWebError::Client( ClientError { error: "Invalid credentials.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() } ));
  }

  // Ensure that password is correct.
  verify_password(&body.password, user.get_password_ref())?;
  
  // Update session struct with new user id and save to valkey
  let new_csrf: String = generate_random_base64url_safe_string(32);

  session.csrf = new_csrf;
  session.id = user.get_id_owned();

  // Serialize the session struct as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let mut connection: redis::aio::MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let _: () = connection.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();

  let return_body = FetchApiRedirect { location: "/featured".to_string() };
  let json_return = serde_json::to_string(&return_body)?;

  Ok(HttpResponse::Ok()
    .content_type("application/json")
    .body(json_return)
  )
}


pub async fn signout(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid: String = extract_http_cookie_val("sidarama", &req);

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  // Update session user id to 0 which is the default for non-logged in users.
  session.id = Uuid::nil();
  session.access_tokens.evernote = None;

  // Serialize the session strcut as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let mut connection: redis::aio::MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let _: () = connection.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();

  let return_body = FetchApiRedirect { location: "/".to_string() };
  let json_return = serde_json::to_string(&return_body)?;

  Ok(HttpResponse::Ok()
    .content_type("application/json")
    .body(json_return)
  )
}


pub async fn signup_submit(body: web::Json<SignupBody>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  let sid: String = extract_http_cookie_val("sidarama", &req);
  let csrf_cookie: String = extract_http_header("SEASURF", &req)?;

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  // Confirm CSRF token.
  if csrf_cookie != session.csrf {
    return Ok(HttpResponse::Forbidden()
            .json("Invalid CSRF token"));
  }

  // Validate email with api (production) TO IMPLEMENT

  // Validate email regex (dev)
  if validate_email(&body.email) == false {
    return Err(NotearamaWebError::Client(ClientError { error: "email is invalid".to_string(), status: StatusCode::BAD_REQUEST.as_u16() }));
  }

  // Validate password strength
  if validate_password(&body.password) == false {
    return Err(NotearamaWebError::Client(ClientError { error: "password is weak".to_string(), status: StatusCode::BAD_REQUEST.as_u16() }));
  }

  // Hash password and create a new user
  let new_user_id: Uuid = create_new_user(&state.pg_pool, &body.email, body.password.to_string()).await?;

  // Update session struct with new user id and save to valkey
  let new_csrf: String = generate_random_base64url_safe_string(32);

  session.csrf = new_csrf;
  session.id = new_user_id;

  // Serialize the session strcut as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let mut connection: redis::aio::MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let _: () = connection.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();


  let user_res = get_user_by_id(&state.pg_pool, &new_user_id).await;


  if let Ok(user) = user_res {
    let mut ctx = tera::Context::new();
    // Send an email verification link.
    let verification_code = generate_random_base64url_safe_string(64);
    let verification_url = format!("http://localhost:6001/email-verify?code={}", &verification_code);
    ctx.insert("verification_url", &verification_url);

    let html: String = match state.tera.render("email-welcome-w-verify.html", &ctx) {
      Ok(r) => r,
      Err(_) => {
        // Increment the HTTP 500 counter
        state.metrics.update_http_500_total();
        return Err(NotearamaWebError::Client( ClientError { error: "Server error. Please try again later.".to_string(), status: StatusCode::INTERNAL_SERVER_ERROR.as_u16() }));
      },
    };

    let sender = Sender::new("Notearama", "tech.support@notearama.com");
    let recipient = Recipient::new(&format!("{} {}", user.get_first_name_ref(), user.get_last_name_ref()), user.get_email_ref());

    let brevo_body = BrevoEmail {
      sender,
      to: vec![recipient],
      subject: "Welcome to Notearama".to_string(),
      html,
    };

    let response = brevo_body.send(&state.http).await;

    if response.is_err() {
      eprintln!("Welcome email could not be sent to new user with email address: {}", user.get_email_ref());
    } else {
      // Store the code in valkey with user email for 24h.
      let _: () = connection.set_ex(verification_code, user.email.clone(),  86400).await.map_err(|e| format!("{}", e)).unwrap();
      // Store a key with user email for the profile page checks for 24h.
      let _: () = connection.set_ex(format!("verify/{}", user.get_email_ref()), "",  86400).await.map_err(|e| format!("{}", e)).unwrap();
    }
  } else {
    state.metrics.update_http_500_total();    
    return Err(NotearamaWebError::Client( ClientError { error: "Server error. Please try again later.".to_string(), status: StatusCode::INTERNAL_SERVER_ERROR.as_u16() }));
  }


  let return_body: FetchApiRedirect = FetchApiRedirect { location: "/profile".to_string() };
  let json_return: String = serde_json::to_string(&return_body)?;

  Ok(HttpResponse::Created()
    .content_type("application/json")
    .body(json_return)
  )
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// USER ///////////////////////////////////////////////////////////////////////////////////////////


pub async fn profile_submission(body: Json<ProfileData>, req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
  // Get session id from cookie.
  let sid: String = extract_http_cookie_val("sidarama", &req);
  // Get CSRF Token from cookie.
  let csrf_cookie: String = extract_http_header("SEASURF", &req)?;

  let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let mut session: SessionUser = get_session(&mut valkey_conn, &sid).await?;

  // Confirm CSRF token.
  if csrf_cookie != session.csrf {
    eprintln!("Invalid CSRF Token received from session with id: {}", &session.id);
    return Err(NotearamaWebError::ActixServer("Invalid CSRF".to_string()));
  }

  let user: User = match get_user_by_id(&state.pg_pool, &session.id).await {
    Ok(u) => u,
    Err(_) => {
      let client_error: ClientError = ClientError { error: "No such user".to_string(), status: StatusCode::NOT_FOUND.as_u16() };
      return Ok(HttpResponse::NotFound()
                .content_type("application/json")
                .body(serde_json::to_string(&client_error)?)
      );
    },
  };

  // Generate new CSRF token and save to session.
  // Update session struct with new user id and save to valkey
  let new_csrf: String = generate_random_base64url_safe_string(32);
  session.csrf = new_csrf;

  // Serialize the session struct as bytes for Valkey
  let json_sess: String = serde_json::to_string(&session)?;
  let session_bytes: &[u8] = &Bytes::from(json_sess);

  let mut connection: redis::aio::MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
  let _: () = connection.set(sid.clone(), session_bytes).await.map_err(|e| format!("{}", e)).unwrap();

  let mut cookie: Cookie<'_> = Cookie::new("seasurfarama", &session.csrf);
  cookie.set_path("/profile");
  cookie.set_same_site(SameSite::Strict);

  let (profile_data, profile_status) = body.validate_all();
  let json_return: String = serde_json::to_string(&profile_data)?;

  if profile_status.is_forbidden {
    return Ok(HttpResponse::Forbidden()
              .cookie(cookie)
              .insert_header(("Content-Security-Policy",
                format!("default-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self';")
              ))
              .insert_header(("Cache-Control", "no-store, private"))
              .content_type("application/json")
              .body(json_return)
    );
  } else if profile_status.is_bad {
      return Ok(HttpResponse::BadRequest()
                .cookie(cookie)
                .insert_header(("Content-Security-Policy",
                  format!("default-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self';")
                ))
                .insert_header(("Cache-Control", "no-store, private"))
                .content_type("application/json")
                .body(json_return)
      );
  } else {
      let _ = update_user_profile(&profile_data, &user.get_id_owned(), &state.pg_pool).await?;
      return Ok(HttpResponse::NoContent()
                .cookie(cookie)
                .insert_header(("Content-Security-Policy",
                  format!("default-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self';")
                ))
                .insert_header(("Cache-Control", "no-store, private"))
                .content_type("application/json")
                .finish()
      );
  }
}


///////////////////////////////////////////////////////////////////////////////////////////////////








// TEST SUITE /////////////////////////////////////////////////////////////////////////////////////

// use crate::db::query::delete_test_user;
// use actix_web::http::header::ContentType;

// pub async fn test_user_delete(req: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, NotearamaWebError> {
//   let sid: String = extract_http_cookie_val("sidarama", &req);

//   let mut valkey_conn: MultiplexedConnection = state.redis_client.get_multiplexed_async_connection().await?;
//   let session: SessionUser = get_session(&mut valkey_conn, &sid).await?;
//   let user = get_user_by_id(&state.pg_pool, &session.id).await?;

//   if user.email != "brian@notearama.com" {
//     return Ok(HttpResponse::Forbidden().finish());
//   }

//   let _rows_affected = delete_test_user(&state.pg_pool).await?;
//   Ok(HttpResponse::Ok()
//     .insert_header(("Cache-Control", "no-store, private"))
//     .insert_header(ContentType::json())
//     .body("Test user deleted successfully")
//   )
// }


///////////////////////////////////////////////////////////////////////////////////////////////////