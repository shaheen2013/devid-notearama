use actix_web::HttpRequest;
use argon2::{
  password_hash::{
      rand_core::OsRng,
      PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
  },
  Argon2
};
use hex;
use sha2::{Sha256, Digest};


use crate::error::NotearamaWebError;


use super::client::ClientError;

// FUNCTIONS //////////////////////////////////////////////////////////////////////////////////////


pub fn hash_password(password: String) -> Result<String, NotearamaWebError> {
  let salt = SaltString::generate(OsRng); // How important is &mut here ?...
  let argon = Argon2::default();
  let password_hash = argon.hash_password(password.as_bytes(), &salt)?;
  Ok(password_hash.to_string())
}

// pub fn gen_new_username(guid: &str) -> String {
//     // Hash the email using SHA-256
//     let mut hasher = Sha256::new();
//     hasher.update(guid);
//     let result = hasher.finalize();

//     // Convert the hash to a hex string
//     let hash_string: String = hex::encode(result);
//   hash_string
// }

pub fn verify_password(form_pass: &str, stored_hash: &str) -> Result<(), NotearamaWebError> {
  let stored_password_hash = PasswordHash::new(stored_hash)
  .map_err(|e| NotearamaWebError::Argon(format!("{}", e.to_string())))?;

  let argon = Argon2::default();

  argon
  .verify_password(form_pass.as_bytes(), &stored_password_hash)
  .map(|_| true) // If verification succeeds, return `true`
  .map_err(|_| NotearamaWebError::Client(ClientError { error: "Invalid credentials.".to_string(), status: 400 }))?;

  Ok(())
}

pub fn is_client_fetch(req: &HttpRequest) -> bool {
    req.headers().contains_key("X-Notearama-Fetch")
}


///////////////////////////////////////////////////////////////////////////////////////////////////
