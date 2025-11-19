
use crate::data::{AdminSession, SubmissionsBeingReviewed};
use crate::error::NotearamaWebError;
use redis::Client;
use redis::aio::MultiplexedConnection;
use redis::{AsyncCommands, RedisError};
use std::sync::Arc;
use std::env;
use std::collections::HashMap;
use log::{debug};

pub fn get_redis_client() -> Result<Arc<Client>, NotearamaWebError> {
  let redis_host = env::var("REDIS_HOST").unwrap_or_else(|_| "localhost".to_string());
  let redis_port = env::var("REDIS_PORT").unwrap_or_else(|_| "6379".to_string());
  let redis_password = env::var("REDIS_PASSWORD").unwrap_or_else(|_| "".to_string());
  
  debug!("Redis configuration - Host: {}, Port: {}, Password: {}", 
         redis_host, redis_port, if redis_password.is_empty() { "none" } else { "set" });
  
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

pub async fn get_session(conn: &mut MultiplexedConnection, sid: &str) -> Result<AdminSession, NotearamaWebError> {
  // ADD PREFIX TO SESSION KEY
  let prefixed_sid = format!("admin_session:{}", sid);
  let rv: Result<Vec<u8>, RedisError> = conn.get(prefixed_sid).await;

  match rv {
    Ok(data) => {
      if data.len() > 0 {
        let session_str: String = String::from_utf8(data)?;
        let session: AdminSession = serde_json::from_str(&session_str)?;

        Ok(session)
      } else {
        return Err(NotearamaWebError::ActixServer("redis_utils:get_session -> Redis returned no data.".to_string()));
      }
    },
    Err(e) => {
      eprintln!("REDIS ERROR: {}", e.to_string());
      return Err(NotearamaWebError::ActixServer(e.to_string()));
    },
  }
}

pub async fn expire_key(conn: &mut MultiplexedConnection, key: &str) -> Result<(), NotearamaWebError> {
  // ADD PREFIX TO SESSION KEY (only for session keys, not other keys)
  let prefixed_key = if key.contains("admin_session:") {
    key.to_string()
  } else {
    format!("admin_session:{}", key)
  };
  let unit_type: () = conn.del(prefixed_key).await?;
  Ok(unit_type)
}

pub async fn get_submissions_tracker(conn: &mut MultiplexedConnection) -> Result<SubmissionsBeingReviewed, NotearamaWebError> {
  match conn.get::<_, Option<Vec<u8>>>("admin_submissions_tracker").await {
    Ok(Some(data)) => {
      if data.len() > 0 {
        let tracker_str: String = String::from_utf8(data)?;
        let tracker: SubmissionsBeingReviewed = serde_json::from_str(&tracker_str)?;
        Ok(tracker)
      } else {
        Ok(SubmissionsBeingReviewed { map: HashMap::new() })
      }
    },
    Ok(None) | Err(_) => {
      // Return empty tracker if key doesn't exist or error occurs
      Ok(SubmissionsBeingReviewed { map: HashMap::new() })
    },
  }
}