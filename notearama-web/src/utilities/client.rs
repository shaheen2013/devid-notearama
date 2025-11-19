use serde::{Deserialize, Serialize};


// STRUCT /////////////////////////////////////////////////////////////////////////////////////////


#[derive(Serialize, Deserialize, Debug)]
pub struct ClientError {
  pub error: String,
  pub status: u16,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ClientSuccess {
  pub msg: String,
}

#[derive(Serialize, Debug)]
pub struct FetchApiRedirect {
  pub location: String,
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// FUNCTIONS //////////////////////////////////////////////////////////////////////////////////////


pub fn capitalize_first_char(username: &str) -> Option<char> {
  // Extract the first character, capitalize it, and return it
  username.chars().next().map(|first_char| first_char.to_uppercase().next().unwrap())
}


///////////////////////////////////////////////////////////////////////////////////////////////////