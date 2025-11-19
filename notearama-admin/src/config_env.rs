use once_cell::sync::Lazy;
use std::env;


// APPLICATION ////////////////////////////////////////////////////////////////////////////////////

pub static NOTEARAMA_SALT_STRING: Lazy<String> = Lazy::new(|| {
  env::var("NOTEARAMA_SALT_STRING").expect("NOTEARAMA_SALT_STRING not found in environment.")
});

pub static NOTEARAMA_BASE_URL: Lazy<String> = Lazy::new(|| {
  env::var("NOTEARAMA_BASE_URL").expect("NOTEARAMA_BASE_URL not found in environment.")
});

///////////////////////////////////////////////////////////////////////////////////////////////////


// AWS - S3 ///////////////////////////////////////////////////////////////////////////////////////


pub static AWS_S3_ACCESS_KEY: Lazy<String> = Lazy::new(|| {
  env::var("AWS_S3_ACCESS_KEY").expect("AWS_S3_ACCESS_KEY not found in environment.")
});

pub static AWS_S3_SECRET_KEY: Lazy<String> = Lazy::new(|| {
  env::var("AWS_S3_SECRET_KEY").expect("AWS_S3_SECRET_KEY not found in environment.")
});

pub static AWS_S3_REGION: Lazy<String> = Lazy::new(|| {
  env::var("AWS_S3_REGION").expect("AWS_S3_REGION not found in environment.")
});

pub static AWS_S3_BUCKET: Lazy<String> = Lazy::new(|| {
  env::var("AWS_S3_BUCKET").expect("AWS_S3_BUCKET not found in environment.")
});


///////////////////////////////////////////////////////////////////////////////////////////////////


// DATABASE - POSTGRES ////////////////////////////////////////////////////////////////////////////

pub static DATABASE_URL: Lazy<String> = Lazy::new(|| {
  env::var("DATABASE_URL").expect("DATABASE_URL not found in environment.")
});


///////////////////////////////////////////////////////////////////////////////////////////////////


// EMAIL RELAY - BREVO ////////////////////////////////////////////////////////////////////////////

pub static BREVO_EMAIL_URL: Lazy<String> = Lazy::new(|| {
  env::var("BREVO_EMAIL_URL").expect("BREVO_EMAIL_URL not found in environment.")
});

pub static BREVO_API_KEY: Lazy<String> = Lazy::new(|| {
  env::var("BREVO_API_KEY").expect("BREVO_API_KEY not found in environment.")
});

///////////////////////////////////////////////////////////////////////////////////////////////////


// OAUTH - GOOGLE /////////////////////////////////////////////////////////////////////////////////

pub static OAUTH_GOOGLE_CLIENT_ID: Lazy<String> = Lazy::new(|| {
  env::var("OAUTH_GOOGLE_CLIENT_ID").expect("OAUTH_GOOGLE_CLIENT_ID not found in environment.")
});

pub static OAUTH_GOOGLE_SECRET: Lazy<String> = Lazy::new(|| {
  env::var("OAUTH_GOOGLE_SECRET").expect("OAUTH_GOOGLE_SECRET not found in environment.")
});

pub static OAUTH_GOOGLE_AUTH_URL: Lazy<String> = Lazy::new(|| {
  env::var("OAUTH_GOOGLE_AUTH_URL").expect("OAUTH_GOOGLE_AUTH_URL not found in environment.")
});

pub static OAUTH_GOOGLE_TOKEN_URL: Lazy<String> = Lazy::new(|| {
  env::var("OAUTH_GOOGLE_TOKEN_URL").expect("OAUTH_GOOGLE_TOKEN_URL not found in environment.")
});

pub static OAUTH_GOOGLE_USERINFO_URL: Lazy<String> = Lazy::new(|| {
  env::var("OAUTH_GOOGLE_USERINFO_URL").expect("OAUTH_GOOGLE_USERINFO_URL not found in environment.")
});

pub static OAUTH_GOOGLE_JWKS_URL: Lazy<String> = Lazy::new(|| {
  env::var("OAUTH_GOOGLE_JWKS_URL").expect("OAUTH_GOOGLE_JWKS_URL not found in environment.")
});

pub static OAUTH_GOOGLE_SCOPE: Lazy<String> = Lazy::new(|| {
  env::var("OAUTH_GOOGLE_SCOPE").expect("OAUTH_GOOGLE_SCOPE not found in environment.")
});

pub static OAUTH_GOOGLE_REDIRECT: Lazy<String> = Lazy::new(|| {
  env::var("OAUTH_GOOGLE_REDIRECT").expect("OAUTH_GOOGLE_REDIRECT not found in environment.")
});

pub static OAUTH_GOOGLE_ISS: Lazy<String> = Lazy::new(|| {
  env::var("OAUTH_GOOGLE_ISS").expect("OAUTH_GOOGLE_ISS not found in environment.")
});


///////////////////////////////////////////////////////////////////////////////////////////////////