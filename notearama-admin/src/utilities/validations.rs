use regex::Regex;

use crate::error::NotearamaWebError;

pub fn validate_email(input: &str) -> bool {
  let re = Regex::new(r"^[a-zA-Z0-9._-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,6}$").unwrap();
  re.is_match(input)
}

pub fn validate_password(input: &str) -> bool {
  if input.len() < 14 { // Ensure a minimum length of 14
    return false;
  } else {
    let mut has_capitol: bool = false; // Password must contain a capitol letter.
    let mut has_lower: bool = false; // Password must contain a lowercase letter.
    let mut has_symbol: bool = false; // Password must contain a special symbol
  
    for c in input.as_bytes() {
      if c.is_ascii_uppercase() {
        has_capitol = true;
      } else if c.is_ascii_lowercase() {
          has_lower = true;
      } else if c.is_ascii_punctuation() {
          has_symbol = true;
      }
    }
  
    has_capitol && has_lower && has_symbol
  }
}

pub fn validate_phone_number(input: &str) -> Result<bool, NotearamaWebError> {
    let input = input.trim();
    println!("TRIMMED INPUT: {}", input);
    let re = Regex::new(r"^\d{8,15}$")?;
    Ok(re.is_match(input))
}