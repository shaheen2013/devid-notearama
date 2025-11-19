use crate::error::NotearamaWebError;
use redis::Client;
use redis::aio::MultiplexedConnection;
use redis::AsyncCommands;
use std::sync::Arc;
use std::env;

use crate::utilities::oauth::SessionUser;

use log::{debug, info, warn, error};


// FUNCTIONS //////////////////////////////////////////////////////////////////////////////////////


pub fn get_redis_client() -> Result<Arc<Client>, NotearamaWebError> {
  let redis_host = env::var("REDIS_HOST").unwrap_or_else(|_| "localhost".to_string());
  let redis_port = env::var("REDIS_PORT").unwrap_or_else(|_| "6379".to_string());
  let redis_password = env::var("REDIS_PASSWORD").unwrap_or_else(|_| "".to_string());
  
  // Debug logging
  debug!("Redis configuration - Host: {}, Port: {}, Password: {}", 
         redis_host, redis_port, if redis_password.is_empty() { "none" } else { "set" });
  
  // Build Redis URL
  let redis_url = if redis_password.is_empty() {
      format!("redis://{}:{}", redis_host, redis_port)
  } else {
      format!("redis://:{}@{}:{}", redis_password, redis_host, redis_port)
  };
  
  debug!("Generated Redis URL: {}", redis_url);
  
  let client: Client = Client::open(redis_url)?;
  let redis_client: Arc<Client> = Arc::new(client);
  Ok(redis_client)
}

pub async fn get_session(conn: &mut MultiplexedConnection, sid: &str) -> Result<SessionUser, NotearamaWebError> {
  let rv: Vec<u8> = conn.get(sid).await?;
  let session_str: String = String::from_utf8(rv)?;
  let session: SessionUser = serde_json::from_str(&session_str)?;

  Ok(session)
}

pub async fn get_reset_pass_token(conn: &mut MultiplexedConnection, token: &str) -> Result<String, NotearamaWebError> {
  let rv: Vec<u8> = conn.get(token).await?;
  let email_str: String = String::from_utf8(rv)?;

  Ok(email_str)
}

pub async fn expire_key(conn: &mut MultiplexedConnection, key: &str) -> Result<(), NotearamaWebError> {
  let unit_type: () = conn.del(key).await?;
  Ok(unit_type)
}


///////////////////////////////////////////////////////////////////////////////////////////////////