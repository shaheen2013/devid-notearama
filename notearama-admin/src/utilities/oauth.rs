use data_encoding::BASE64URL_NOPAD;
use hmac::{Hmac, Mac};
use jsonwebtoken::{decode, decode_header, DecodingKey, Header as JWTHeader, TokenData, Validation};
use rand::{Rng, RngCore};
use rand::prelude::ThreadRng;
use reqwest::Client;
use serde::{Serialize, Deserialize};
use sha2::{Sha256, Digest as Sha256Digest};
use std::collections::HashMap;
use std::env;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;


use crate::config_env::{
  OAUTH_GOOGLE_CLIENT_ID,
  OAUTH_GOOGLE_ISS,
  OAUTH_GOOGLE_JWKS_URL,
  OAUTH_GOOGLE_USERINFO_URL,
};
use crate::error::NotearamaWebError;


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
  let mut url_safe = BASE64URL_NOPAD.encode(&bytes);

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

  BASE64URL_NOPAD.encode(hash.as_slice())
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
    pub token_type: String,
    pub expires_in: i32,
    // pub refresh_token: Option<String>,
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

#[derive(Deserialize, Debug)]
pub struct GoogleUser {
    pub email: Option<String>,
    pub verified_email: Option<bool>,
    pub name: Option<String>,
    pub given_name: Option<String>,
    pub family_name: Option<String>,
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


pub fn url_decode(encoded: &str) -> String {
    let mut output: Vec<u8> = Vec::new();
    let mut chars = encoded.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '%' {
            // Ensure that there are at least 2 more characters to form a percent-encoded byte
            if let (Some(first), Some(second)) = (chars.next(), chars.next()) {
                // Attempt to decode the two characters after the '%' as a hexadecimal number
                let hex = format!("{}{}", first, second);
                if let Ok(decoded_byte) = u8::from_str_radix(&hex, 16) {
                    output.push(decoded_byte); // Push the decoded byte
                } else {
                    output.push(b'%'); // If the percent sequence is invalid, keep the '%' symbol
                    output.push(first as u8);
                    output.push(second as u8);
                }
            } else {
                output.push(b'%'); // If there are not enough characters, push '%' as is
            }
        } else {
            output.push(c as u8); // Copy regular characters as they are
        }
    }

    String::from_utf8(output).unwrap()
}





// IMPL ///////////////////////////////////////////////////////////////////////////////////////////






///////////////////////////////////////////////////////////////////////////////////////////////////

pub fn generate_epoch_secs_timestamp() -> u64 {
    // Get the current time since UNIX_EPOCH
    let start = SystemTime::now();
    let duration = start.duration_since(UNIX_EPOCH)
        .expect("Nani kore?!");

    // Get the timestamp in seconds
    duration.as_secs()
}


