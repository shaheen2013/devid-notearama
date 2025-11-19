use actix_web::HttpRequest;
use argon2::{
  password_hash::{
      rand_core::OsRng,
      PasswordHasher, SaltString,
  },
  Argon2
};

use hmac::{Hmac, Mac};
use sha2::Sha256;
use uuid::Uuid;

use crate::error::NotearamaWebError;



pub fn hash_password(password: String) -> Result<String, NotearamaWebError> {
  let salt = SaltString::generate(OsRng); // How important is &mut here ?...
  let argon = Argon2::default();
  let password_hash = argon.hash_password(password.as_bytes(), &salt)?;
  Ok(password_hash.to_string())
}

pub fn generate_public_id(uuid: &Uuid, salt: &str) -> String {
    let mut mac: Hmac<Sha256> = Mac::new_from_slice(salt.as_bytes()).unwrap();
    mac.update(uuid.as_bytes());
    let result = mac.finalize();
    hex::encode(result.into_bytes())
}


pub fn is_client_fetch(req: &HttpRequest) -> bool {
    req.headers().contains_key("X-Notearama-Fetch")
}
