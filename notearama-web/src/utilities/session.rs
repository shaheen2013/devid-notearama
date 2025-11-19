use redis::aio::MultiplexedConnection;
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};


use crate::error::NotearamaWebError;


use super::oauth::SessionUser;


// STRUCT /////////////////////////////////////////////////////////////////////////////////////////


#[derive(Serialize, Deserialize, Debug)]
pub struct SignupBody {
  pub email: String,
  pub password: String,
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// FUNCTIONS //////////////////////////////////////////////////////////////////////////////////////


pub async fn get_session_user(sid: &str, valkey: &mut MultiplexedConnection) -> Result<SessionUser, NotearamaWebError> {
  let rv: Vec<u8> = valkey.get(&sid).await?;
  let session_str: String = String::from_utf8(rv)?;
  let session: SessionUser = serde_json::from_str(&session_str)?;

  Ok(session)
}


///////////////////////////////////////////////////////////////////////////////////////////////////