use base64::{engine::general_purpose::URL_SAFE_NO_PAD, engine::general_purpose::STANDARD, Engine as _};
use hmac::{Hmac, Mac};
use jsonwebtoken::{decode, decode_header, DecodingKey, Header as JWTHeader, TokenData, Validation};
use rand::{Rng, RngCore};
use rand::prelude::ThreadRng;
use redis::aio::MultiplexedConnection;
use redis::AsyncCommands;
use reqwest::Client;
use serde::{Serialize, Deserialize};
use sha1::{Sha1, Digest as Sha1Digest};
use sha2::Sha256;
use std::collections::HashMap;
use std::env;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;


use crate::config_env::{
  EVERNOTE_CONSUMER_KEY,
  EVERNOTE_CONSUMER_SECRET,
  EVERNOTE_OAUTH_CALLBACK,
  EVERNOTE_OAUTH_TEMP_URL,
  EVERNOTE_ACTION_URL,
  OAUTH_GOOGLE_CLIENT_ID,
  OAUTH_GOOGLE_ISS,
  OAUTH_GOOGLE_JWKS_URL,
  OAUTH_GOOGLE_USERINFO_URL,
};
use crate::error::NotearamaWebError;


// STRUCT /////////////////////////////////////////////////////////////////////////////////////////


#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct GoogleOpenIDConfig {
  issuer: String,
  authorization_endpoint: String,
  device_authorization_endpoint: String,
  token_endpoint: String,
  userinfo_endpoint: String,
  revocation_endpoint: String,
  jwks_uri: String,
  response_types_supported: Vec<String>,
  subject_types_supported: Vec<String>,
  id_token_signing_alg_values_supported: Vec<String>,
  scopes_supported: Vec<String>,
  token_endpoint_auth_methods_supported: Vec<String>,
  claims_supported: Vec<String>,
  code_challenge_methods_supported: Vec<String>,
  grant_types_supported: Vec<String>,
}


#[derive(Debug, Serialize, Deserialize)]
pub struct AccessTokens {
  pub evernote: Option<EvernoteAccessToken>,
}


#[derive(Serialize, Deserialize, Debug)]
pub struct GoogleOauthCallback {
  pub code: String,
  pub state: String,
}


#[derive(Serialize, Deserialize, Debug)]
pub struct GoogleOAuthState {
  pub sid: String,
  pub pkce_code_verifier: String, // random between 43-128 len
  pub nonce: String,
  pub state: String,
}

#[derive(Deserialize, Debug)]
pub struct GoogleOAuthResponse {
    pub access_token: String,
    pub id_token: String,
    #[allow(dead_code)]
    pub token_type: String,
    #[allow(dead_code)]
    pub expires_in: i32,
    #[allow(dead_code)]
    pub scope: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ProtectedRouteBooleans {
  pub pass_reset_sent: bool,
  pub pass_reset_success: bool,
  pub notebooks_list: bool,
}

impl ProtectedRouteBooleans {
  pub fn new() -> Self {
    ProtectedRouteBooleans {
      pass_reset_sent: false,
      pass_reset_success: false,
      notebooks_list: false,
    }
  }
}


#[derive(Serialize, Deserialize, Debug)]
pub struct SessionUser {
  pub id: Uuid,
  pub csrf: String,
  pub user_agents: Vec<String>,
  pub location: Vec<String>,
  pub ips: Vec<String>,
  pub access_tokens: AccessTokens,
  pub protected: ProtectedRouteBooleans,
}

impl SessionUser {
  pub fn is_user_logged_in(&self) -> bool {
    if self.id == Uuid::nil() {
      false
    } else {
      true
    }
  }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct OpenIdAddress {
    pub formatted: Option<String>,
    pub street_address: Option<String>,
    pub locality: Option<String>,
    pub region: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub aud: Option<String>,         // Optional. Audience
    pub exp: usize,          // Required (validate_exp defaults to true in validation). Expiration time (as UTC timestamp)
    pub iat: usize,          // Optional. Issued at (as UTC timestamp)
    pub iss:  Option<String>,         // Optional. Issuer
    pub nbf: Option<usize>,          // Optional. Not Before (as UTC timestamp)
    pub sub:  Option<String>,         // Optional. Subject (whom token refers to)
    pub nonce:  Option<String>,
    pub address: Option<OpenIdAddress>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GoogleKey {
    pub kty: String,
    pub alg: String,
    pub kid: String,
    pub crv: Option<String>,
    pub x: Option<String>,
    pub y: Option<String>,
    pub n: Option<String>,
    pub e: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JWKeys {
    pub keys: Vec<GoogleKey>,
}

#[derive(Deserialize, Debug)]
pub struct GoogleUser {
    pub email: Option<String>,
    #[allow(dead_code)]
    pub verified_email: Option<bool>,
    #[allow(dead_code)]
    pub name: Option<String>,
    pub given_name: Option<String>,
    pub family_name: Option<String>,
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// FUNCTIONS //////////////////////////////////////////////////////////////////////////////////////


pub fn generate_public_id(uuid: &Uuid, salt: &str) -> String {
    let mut mac: Hmac<Sha256> = Mac::new_from_slice(salt.as_bytes()).unwrap();
    mac.update(uuid.as_bytes());
    let result = mac.finalize();
    hex::encode(result.into_bytes())
}


pub fn generate_random_base64url_safe_string(len: usize) -> String {
  let mut rng: ThreadRng = rand::rng(); // Use system-level RNG (secure)
  let mut bytes: Vec<u8> = vec![0u8; len];
  rng.fill_bytes(&mut bytes);
  
  // Encode the bytes as a URL-safe base64 string
  //let mut url_safe = BASE64URL_NOPAD.encode(&bytes);
  let mut url_safe = URL_SAFE_NO_PAD.encode(&bytes);

  url_safe.truncate(128);

  url_safe
}

pub fn generate_code_verifier() -> String {
  let mut rng: ThreadRng = rand::rng();
  let random_len: usize  = rng.random_range(43..128);

  generate_random_base64url_safe_string(random_len)
}

pub fn generate_code_challenge(verifier: &str) -> String {
  let mut hasher = Sha256::new();
  hasher.update(verifier.as_bytes());
  let hash = hasher.finalize();

  //BASE64URL_NOPAD.encode(hash.as_slice())
  URL_SAFE_NO_PAD.encode(hash.as_slice())
}


pub async fn get_google_user(
  oauth: &GoogleOAuthResponse,
  client: &Client,
) -> Result<GoogleUser, NotearamaWebError> {
  let url: String = format!("{}?alt=json&access_token={}", *OAUTH_GOOGLE_USERINFO_URL, &oauth.access_token);

  // id token is used as the Bearer Token
  let response: reqwest::Response = client.get(url).bearer_auth(&oauth.id_token).send().await.unwrap();

  if response.status().is_success() {
      let user_info: GoogleUser = response.json::<GoogleUser>().await.unwrap();
      Ok(user_info)
  } else {
      Err(NotearamaWebError::ActixServer("An error occurred while trying to retrieve user information from google.".to_string()))
  }
}


async fn fetch_google_public_keys(client: &Client) -> Result<JWKeys, NotearamaWebError> {
  let res = client.get(&(*OAUTH_GOOGLE_JWKS_URL)).send().await?;
  let jwks: JWKeys = res.json::<JWKeys>().await?;
  Ok(jwks)
}

pub async fn verify_google_id_token(client: &Client, id_token: &str) -> Result<Claims, NotearamaWebError> {
  // Step 1: Decode the header to get the 'kid'
  let header: JWTHeader = decode_header(id_token)?;
  let kid: String = match header.kid {
      Some(kid) => kid,
      None => return Err(NotearamaWebError::ActixServer("Missing 'kid' in the token header".to_string())),
  };

  // Obtain iss from env to verify this token claims field.
  let _iss: String = env::var("OAUTH_GOOGLE_ISS").expect("Google Issuer is missing from env.");

  // Step 2: Fetch the public keys from Google's certs endpoint
  let jw: JWKeys = fetch_google_public_keys(&client).await?;

  // Step 3: Find the key with the matching 'kid'
  let public_key: &GoogleKey = jw.keys.iter().find(|cert: &&GoogleKey| cert.kid == kid)
      .ok_or(NotearamaWebError::ActixServer("Public key for 'kid' not found".to_string()))?;

  // Step 4: Build the public key from the modulus ('n') and exponent ('e')
  let n = match &public_key.n {
    Some(n) => n,
    None => return Err(NotearamaWebError::ActixServer("Key with matching 'kid' is missing a modulus component.".to_string())),
  };

  let e = match &public_key.e {
    Some(e) => e,
    None => return Err(NotearamaWebError::ActixServer("Key with matching 'kid' is missing an exponent component.".to_string())),
  };
  
  let rsa_key = DecodingKey::from_rsa_components(&n, &e)?;

  // Step 5: Validate the JWT with the public key
  let mut validation = Validation::new(header.alg);
  validation.validate_exp = true;
  validation.validate_nbf = true;
  validation.set_issuer(&[&(*OAUTH_GOOGLE_ISS)]);
  validation.set_audience(&[&(*OAUTH_GOOGLE_CLIENT_ID)]);
  validation.set_required_spec_claims(&["exp", "aud", "iss"]);

  let token_data: TokenData<Claims> = decode::<Claims>(
      id_token,
      &rsa_key,
      &validation,
  )?;

  Ok(token_data.claims)
}


pub fn url_encode(str: &str) -> String {
    let mut encode_map = HashMap::new();
    // Define special characters to encode
    let encode_chars: &[u8] = b" !\"#$%&'()*+,/:;<=>?@[\\]^`{|}~";
    
    for &byte in encode_chars.iter() {
        encode_map.insert(byte, format!("%{:02X}", byte));
    }

    let mut output: Vec<u8> = Vec::new();

    for b in str.as_bytes() {
        if b.is_ascii_alphanumeric() || *b == b'_' || *b == b'.' || *b == b'-' {
            output.push(*b); // Copy over alphanumeric and some other safe characters directly
        } else {
            if let Some(encoded) = encode_map.get(b) {
                output.extend_from_slice(encoded.as_bytes()); // Encode the special characters
            } else {
                // If we didn't specify an encoding for the character
                output.push(*b);
            }
        }
    }

    String::from_utf8(output).unwrap()
}


///////////////////////////////////////////////////////////////////////////////////////////////////



// OAUTH 1.0a //////////////////////////////////////////////////////////////////////////////////


// CONSTANTS //////////////////////////////////////////////////////////////////////////////////////


const EMPTY_BODY_HASH: &'static str = "2jmj7l5rSw0yVb/vlWAYkK/YBwk=";


///////////////////////////////////////////////////////////////////////////////////////////////////


// STRUCT /////////////////////////////////////////////////////////////////////////////////////////


#[derive(Deserialize, Debug)]
pub struct EvernoteOauth1aTempTokenResponse {
  pub oauth_token: Option<String>,
  pub oauth_token_secret: Option<String>,
  pub oauth_callback_confirmed: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct EvernoteOauth1aFlow {
  pub oauth_token: String,
  pub oauth_token_secret: String,
}


#[derive(Debug, Deserialize)]
pub struct EvernoteOauth1aCallbackRequest {
  pub oauth_token: Option<String>,
  pub oauth_verifier: Option<String>,
  #[allow(dead_code)]
  pub sandbox_lnb: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct EvernoteOauth1aAccessTokenResponse {
  pub oauth_token: Option<String>,
  #[allow(dead_code)]
  pub oauth_token_secret: Option<String>,
  pub edam_shard: Option<String>,
  #[serde(rename = "edam_userId")]
  pub edam_user_id: Option<i64>,
  pub edam_expires: Option<i64>,
  #[serde(rename = "edam_noteStoreUrl")]
  pub edam_note_store_url: Option<String>,
  #[serde(rename = "edam_webApiUrlPrefix")]
  pub edam_web_api_url_prefix: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EvernoteAccessToken {
  pub oauth_token: String,
  pub oauth_token_secret: String,
  pub edam_shard: String,
  pub edam_user_id: i64,
  pub edam_expires: i64,
  pub edam_note_store_url: String,
  pub edam_web_api_url_prefix: String,
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// IMPL ///////////////////////////////////////////////////////////////////////////////////////////


impl EvernoteOauth1aTempTokenResponse {
  pub fn generate_ev_oauth_flow_obj(&self) -> Result<EvernoteOauth1aFlow, NotearamaWebError> {
    let oauth_token: String;
    let oauth_token_secret: String;

    if let Some(ot) = &self.oauth_token {
      oauth_token = ot.to_string();
    } else {
      return Err(NotearamaWebError::ActixServer("Evernote did not return a value oauth_token.".to_string()));
    }

    if let Some(ots) = &self.oauth_token_secret {
      oauth_token_secret = ots.to_string();
    } else {
      return Err(NotearamaWebError::ActixServer("Evernote did not return a value oauth_token_secret.".to_string()));
    }

    if let Some(cbc) = self.oauth_callback_confirmed {
      if !cbc {
        // Pretty sure this will never happen...
        eprintln!("\n{}Callback URL passed to Evernote OAuth Temporary Token Request endpoint is not confirmed.", cbc);
      }
    }

    Ok(EvernoteOauth1aFlow {
      oauth_token,
      oauth_token_secret,
    })
  }


}

impl EvernoteOauth1aFlow {
  pub fn generate_auth_url(&self) -> String {
      format!("{}?oauth_token={}", &(*EVERNOTE_ACTION_URL), url_encode(&self.oauth_token))
  } 
}

impl EvernoteOauth1aCallbackRequest {
  pub async fn request_access_token(&self, http_client: &Client, token_secret: &str) -> Result<EvernoteOauth1aAccessTokenResponse, NotearamaWebError> {
    let nonce: String = generate_oauth1_nonce();
    let timestamp: u64 = generate_epoch_secs_timestamp();

    let oauth_token = match &self.oauth_token {
      Some(ot) => ot.clone(),
      None => {
        return Err(NotearamaWebError::ActixServer("Evernote did not return a valid oauth_token".to_string()));
      },
    };

    let oauth_verifier = match &self.oauth_verifier {
      Some(ot) => ot.clone(),
      None => {
        return Err(NotearamaWebError::ActixServer("Evernote did not return a valid oauth_verifier".to_string()));
      },
    };
    // STEP 1: Build the base_string
    
    // The temporary token request should contain a body hash for an empty body.
    // taking out the oauth_body_hash and oauth_callback...
    let query_string: String = format!("oauth_consumer_key={}&oauth_nonce={}&oauth_signature_method=HMAC-SHA1&oauth_timestamp={}&oauth_token={}&oauth_verifier={}&oauth_version=1.0",
          &(*EVERNOTE_CONSUMER_KEY), nonce, timestamp, &oauth_token, &oauth_verifier
    );

    let escaped_query_string: String = url_encode(&query_string);
    let safe_uri: String = url_encode(&EVERNOTE_OAUTH_TEMP_URL);
    let base_string: String = format!("POST&{}&{}", safe_uri, escaped_query_string);

    // STEP 2: Prepare request signature by HMAC hashing the base_string
    let oauth_signature: String = sign_oauth1_request(&base_string.as_bytes(), Some(token_secret.to_string()));

    // STEP 3: Prepare the request
    let form_urlencoded: String = format!("oauth_consumer_key={}&oauth_nonce={}&oauth_signature={}&oauth_signature_method=HMAC-SHA1&oauth_timestamp={}&oauth_token={}&oauth_verifier={}&oauth_version=1.0",
      &url_encode(&EVERNOTE_CONSUMER_KEY), nonce, &oauth_signature, timestamp, &oauth_token, oauth_verifier
    );



    let access_token_res: reqwest::Response = http_client.post(&(*EVERNOTE_OAUTH_TEMP_URL))
                                                  .header("Content-Type", "application/x-www-form-urlencoded")
                                                  .header("Content-Length", &form_urlencoded.len().to_string())
                                                  .body(form_urlencoded)
                                                  .send()
                                                  .await?;

    let body: String = access_token_res.text().await.unwrap();
    println!("Evernote Text Response: {}", body);
    let access_token_obj: EvernoteOauth1aAccessTokenResponse = serde_urlencoded::from_str(&body)?;

    Ok(access_token_obj)
  }
}


impl EvernoteOauth1aAccessTokenResponse {
  pub fn to_access_token(&self) -> Result<EvernoteAccessToken, NotearamaWebError> {
    let oauth_token_secret: String = "".to_string(); // Should be an empty string!

    let oauth_token: String = match &self.oauth_token {
      Some(ot) => {
        ot.to_string()
      },
      None => {
        return Err(NotearamaWebError::ActixServer("Evernote API did not return a valid access token.".to_string()));
      },
    };

    let edam_shard = match &self.edam_shard {
      Some(es) => {
        es.to_string()
      },
      None => {
        return Err(NotearamaWebError::ActixServer("Evernote API did not return a valid edam shard.".to_string()));
      },
    };

    let edam_user_id = match &self.edam_user_id {
      Some(eui) => {
        eui.to_owned()
      },
      None => {
        return Err(NotearamaWebError::ActixServer("Evernote API did not return a valid edam user id.".to_string()));
      },
    };

    let edam_expires = match &self.edam_expires {
      Some(ee) => {
        ee.to_owned()
      },
      None => {
        return Err(NotearamaWebError::ActixServer("Evernote API did not return a valid edam user id.".to_string()));
      },
    };

    let edam_note_store_url = match &self.edam_note_store_url {
      Some(ensu) => {
        ensu.to_string()
      },
      None => {
        return Err(NotearamaWebError::ActixServer("Evernote API did not return a valid edam note store url.".to_string()));
      },
    };

    let edam_web_api_url_prefix = match &self.edam_web_api_url_prefix {
      Some(ewaup) => {
        ewaup.to_string()
      },
      None => {
        return Err(NotearamaWebError::ActixServer("Evernote API did not return a valid edam web api url prefix.".to_string()));
      },
    };

    Ok(EvernoteAccessToken {
      oauth_token,
      oauth_token_secret,
      edam_shard,
      edam_user_id,
      edam_expires,
      edam_note_store_url,
      edam_web_api_url_prefix
    })
  }
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// FUNCTIONS //////////////////////////////////////////////////////////////////////////////////////


pub async fn get_ev_oauth_flow(valkey: &mut MultiplexedConnection, oauth_token: &str) -> Result<EvernoteOauth1aFlow, NotearamaWebError> {
  let rv: Vec<u8> = valkey.get(&oauth_token).await?;
  let flow_str: String = String::from_utf8(rv)?;
  let flow: EvernoteOauth1aFlow  = serde_json::from_str(&flow_str)?;

  Ok(flow)
}


pub fn generate_oauth1_nonce() -> String {
    let mut rng = rand::rng();
    
    // Generate a random length between 14 and 32
    let length: usize = rng.random_range(14..=32);
    
    // Generate a random numeric string of the chosen length
    (0..length)
        .map(|_| rng.random_range(0..10).to_string()) // Generate a random digit between 0 and 9
        .collect() // Collect the digits into a string
}


pub fn generate_epoch_secs_timestamp() -> u64 {
    // Get the current time since UNIX_EPOCH
    let start = SystemTime::now();
    let duration = start.duration_since(UNIX_EPOCH)
        .expect("Nani kore?!");

    // Get the timestamp in seconds
    duration.as_secs()
}


pub fn sign_oauth1_request(base_string: &[u8], token_secret: Option<String>) -> String {
    if let Some(ts) = token_secret {
        // Signing the access token request.
        let key = format!("{}&{}", url_encode(&(*EVERNOTE_CONSUMER_SECRET)), url_encode(&ts));

        let mut hmac = Hmac::<Sha1>::new_from_slice(key.as_bytes()).expect("Invalid key.");
        hmac.update(base_string);
        let hash_res = hmac.finalize().into_bytes();

        //BASE64.encode(&hash_res)
        STANDARD.encode(&hash_res)
    } else {
        // Signing the temporary token request.
        let key = format!("{}&", url_encode(&(*EVERNOTE_CONSUMER_SECRET)));

        let mut hmac = Hmac::<Sha1>::new_from_slice(key.as_bytes()).expect("Invalid key.");
        hmac.update(base_string);
        let hash_res = hmac.finalize().into_bytes();

        //BASE64.encode(&hash_res)
        STANDARD.encode(&hash_res)
    }
}


pub async fn request_temparary_token(http_client: &Client) -> Result<String, NotearamaWebError> {
  let nonce: String = generate_oauth1_nonce();
  let timestamp: u64 = generate_epoch_secs_timestamp();
  // STEP 1: Build the base_string
  
  // The temporary token request should contain a body hash for an empty body.
  let query_string = format!("oauth_body_hash={}&oauth_callback={}&oauth_consumer_key={}&oauth_nonce={}&oauth_signature_method=HMAC-SHA1&oauth_timestamp={}&oauth_version=1.0",
        &url_encode(EMPTY_BODY_HASH), &url_encode(&EVERNOTE_OAUTH_CALLBACK), &(*EVERNOTE_CONSUMER_KEY), nonce, timestamp
  );

  let escaped_query_string: String = url_encode(&query_string);
  let safe_uri: String = url_encode(&EVERNOTE_OAUTH_TEMP_URL);
  let base_string: String = format!("GET&{}&{}", safe_uri, escaped_query_string);

  // STEP 2: Prepare request signature by HMAC hashing the base_string
  let oauth_signature: String = sign_oauth1_request(&base_string.as_bytes(), None);

  // STEP 3: Prepare the request
  let form_urlencoded: String = format!("oauth_body_hash={}&oauth_callback={}&oauth_consumer_key={}&oauth_nonce={}&oauth_signature={}&oauth_signature_method=HMAC-SHA1&oauth_timestamp={}&oauth_version=1.0",
    &url_encode(EMPTY_BODY_HASH), &url_encode(&EVERNOTE_OAUTH_CALLBACK), &url_encode(&EVERNOTE_CONSUMER_KEY), nonce, &url_encode(&oauth_signature), timestamp
  );


  let url: String = format!("{}?{}", &(*EVERNOTE_OAUTH_TEMP_URL), form_urlencoded);

  let token_res = http_client.get(url)
    .send()
    .await;


  match token_res {
    Ok(res) => {
        let body = res.text().await.unwrap();
        return Ok(body);
    },
    Err(e) => {
        eprintln!("Evernote Temporary Token Request Error: {}", e.to_string());
        return Err(NotearamaWebError::ActixServer(e.to_string()));
    },
  }
}


///////////////////////////////////////////////////////////////////////////////////////////////////