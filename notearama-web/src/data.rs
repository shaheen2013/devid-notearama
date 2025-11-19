use actix_web::http::StatusCode;
use once_cell::sync::Lazy;
use regex::Regex;
use reqwest::{
  header::{ACCEPT, CONTENT_TYPE},
  Client,
};
use serde::{Serialize, Deserialize};
use std::{
  collections::HashMap,
  io::Read,
  fs::File, path::Path,
  sync::Arc
};


use crate::{
  config_env::{BREVO_API_KEY, BREVO_EMAIL_URL},
  error::NotearamaWebError,
  utilities::{
    client::ClientError,
  }
};


// CONSTANTS //////////////////////////////////////////////////////////////////////////////////////


pub const CATEGORIES: [CategoryItem; 25] = [
    CategoryItem { id: 1, category: "Animals" },
    CategoryItem { id: 2, category: "Architecture" },
    CategoryItem { id: 3, category: "Art & Design" },
    CategoryItem { id: 4, category: "Automotive" },
    CategoryItem { id: 5, category: "Business" },
    CategoryItem { id: 6, category: "Education" },
    CategoryItem { id: 7, category: "Entertainment" },
    CategoryItem { id: 8, category: "Fashion" },
    CategoryItem { id: 9, category: "Finance" },
    CategoryItem { id: 10, category: "Fitness" },
    CategoryItem { id: 11, category: "Food & Drink" },
    CategoryItem { id: 12, category: "History" },
    CategoryItem { id: 13, category: "Health & Beauty" },
    CategoryItem { id: 14, category: "Home & Garden" },
    CategoryItem { id: 15, category: "How-To/DIY" },
    CategoryItem { id: 16, category: "Lifestyle" },
    CategoryItem { id: 17, category: "Literature" },
    CategoryItem { id: 18, category: "Music" },
    CategoryItem { id: 19, category: "Nature" },
    CategoryItem { id: 20, category: "Politics" },
    CategoryItem { id: 21, category: "Religion & Spirituality" },
    CategoryItem { id: 22, category: "Science" },
    CategoryItem { id: 23, category: "Sports" },
    CategoryItem { id: 24, category: "Technology" },
    CategoryItem { id: 25, category: "Travel" },
];

pub static CATEGORY_MAP_BY_SLUG: Lazy<HashMap<&'static str, i32>> = Lazy::new(|| {
    HashMap::from([
        ("animals", 1),
        ("architecture", 2),
        ("art-design", 3),
        ("automotive", 4),
        ("business", 5),
        ("education", 6),
        ("entertainment", 7),
        ("fashion", 8),
        ("finance", 9),
        ("fitness", 10),
        ("food-drink", 11),
        ("history", 12),
        ("health-beauty", 13),
        ("home-garden", 14),
        ("diy", 15),
        ("lifestyle", 16),
        ("literature", 17),
        ("music", 18),
        ("nature", 19),
        ("politics", 20),
        ("spirituality", 21),
        ("science", 22),
        ("sports", 23),
        ("technology", 24),
        ("travel", 25),
    ])
});



pub static COUNTRIES: Lazy<Arc<Vec<&'static str>>> = Lazy::new(|| {
    Arc::new(vec!["Afghanistan", "Aland Islands", "Albania", "Algeria", "American Samoa", "Andorra", "Angola", "Anguilla", "Antarctica", "Antigua and Barbuda", "Argentina", "Armenia", "Aruba", "Australia", "Austria", "Azerbaijan", "Bahrain", "Bangladesh", "Barbados", "Belarus", "Belgium", "Belize", "Benin", "Bermuda", "Bhutan", "Bolivia", "Bonaire, Sint Eustatius and Saba", "Bosnia and Herzegovina", "Botswana", "Bouvet Island", "Brazil", "British Indian Ocean Territory", "Brunei", "Bulgaria", "Burkina Faso", "Burundi", "Cambodia", "Cameroon", "Canada", "Cape Verde", "Cayman Islands", "Central African Republic", "Chad", "Chile", "China", "Christmas Island", "Cocos (Keeling) Islands", "Colombia", "Comoros", "Congo", "Cook Islands", "Costa Rica", "Cote D'Ivoire (Ivory Coast)", "Croatia", "Cuba", "Curaçao", "Cyprus", "Czech Republic", "Democratic Republic of the Congo", "Denmark", "Djibouti", "Dominica", "Dominican Republic", "Ecuador", "Egypt", "El Salvador", "Equatorial Guinea", "Eritrea", "Estonia", "Eswatini", "Ethiopia", "Falkland Islands", "Faroe Islands", "Fiji Islands", "Finland", "France", "French Guiana", "French Polynesia", "French Southern Territories", "Gabon", "Georgia", "Germany", "Ghana", "Gibraltar", "Greece", "Greenland", "Grenada", "Guadeloupe", "Guam", "Guatemala", "Guernsey", "Guinea", "Guinea-Bissau", "Guyana", "Haiti", "Heard Island and McDonald Islands", "Honduras", "Hong Kong S.A.R.", "Hungary", "Iceland", "India", "Indonesia", "Iran", "Iraq", "Ireland", "Israel", "Italy", "Jamaica", "Japan", "Jersey", "Jordan", "Kazakhstan", "Kenya", "Kiribati", "Kosovo", "Kuwait", "Kyrgyzstan", "Laos", "Latvia", "Lebanon", "Lesotho", "Liberia", "Libya", "Liechtenstein", "Lithuania", "Luxembourg", "Macau S.A.R.", "Madagascar", "Malawi", "Malaysia", "Maldives", "Mali", "Malta", "Man (Isle of)", "Marshall Islands", "Martinique", "Mauritania", "Mauritius", "Mayotte", "Mexico", "Micronesia", "Moldova", "Monaco", "Mongolia", "Montenegro", "Montserrat", "Morocco", "Mozambique", "Myanmar", "Namibia", "Nauru", "Nepal", "Netherlands", "New Caledonia", "New Zealand", "Nicaragua", "Niger", "Nigeria", "Niue", "Norfolk Island", "North Korea", "North Macedonia", "Northern Mariana Islands", "Norway", "Oman", "Pakistan", "Palau", "Palestinian Territory Occupied", "Panama", "Papua New Guinea", "Paraguay", "Peru", "Philippines", "Pitcairn Island", "Poland", "Portugal", "Puerto Rico", "Qatar", "Reunion", "Romania", "Russia", "Rwanda", "Saint Helena", "Saint Kitts and Nevis", "Saint Lucia", "Saint Pierre and Miquelon", "Saint Vincent and the Grenadines", "Saint-Barthelemy", "Saint-Martin (French part)", "Samoa", "San Marino", "Sao Tome and Principe", "Saudi Arabia", "Senegal", "Serbia", "Seychelles", "Sierra Leone", "Singapore", "Sint Maarten (Dutch part)", "Slovakia", "Slovenia", "Solomon Islands", "Somalia", "South Africa", "South Georgia", "South Korea", "South Sudan", "Spain", "Sri Lanka", "Sudan", "Suriname", "Svalbard and Jan Mayen Islands", "Sweden", "Switzerland", "Syria", "Taiwan", "Tajikistan", "Tanzania", "Thailand", "The Bahamas", "The Gambia ", "Timor-Leste", "Togo", "Tokelau", "Tonga", "Trinidad and Tobago", "Tunisia", "Turkey", "Turkmenistan", "Turks and Caicos Islands", "Tuvalu", "Uganda", "Ukraine", "United Arab Emirates", "United Kingdom", "United States", "United States Minor Outlying Islands", "Uruguay", "Uzbekistan", "Vanuatu", "Vatican City State (Holy See)", "Venezuela", "Vietnam", "Virgin Islands (British)", "Virgin Islands (US)", "Wallis and Futuna Islands", "Western Sahara", "Yemen", "Zambia", "Zimbabwe"])
});

pub static COUNTRY_STATES: Lazy<Arc<HashMap<String, States>>> = Lazy::new(|| {  
  let file_path: &Path = Path::new("./static/json/countries-states-obj.min.json");
  let mut file: File = File::open(file_path).expect("Failed to read file ./static/json/countries-states-obj.min.json");
  let mut contents = String::new();
  file.read_to_string(&mut contents).expect("Failed to read json file ./static/json/countries-states-obj.min.json into a string");
  let states_map: HashMap<String, States> = serde_json::from_str(&contents).expect("Failed to parse content of file ./static/json/countries-states-obj.min.json into a HashMap<String, States>");

  Arc::new(states_map)
});


// STRUCTS ////////////////////////////////////////////////////////////////////////////////////////


// Password Reset
#[derive(Serialize, Deserialize)]
pub struct ForgotPassword {
  pub email: String,
}

#[derive(Deserialize)]
pub struct ResetPasswordCode {
  pub code: Option<String>,
}

#[derive(Deserialize)]
pub struct ResetPassword {
  pub code: String,
  pub email: String,
  pub password: String,
}


// Email Verification
#[derive(Deserialize)]
pub struct VerifyEmailCode {
  pub code: Option<String>,
}


// User Profile
#[derive(Deserialize, Debug)]
pub struct States {
  pub states: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ProfileData {
  pub first_name: Option<String>,
  pub last_name: Option<String>,
  pub phone: Option<String>,
  pub mobile: Option<String>,
  pub country: Option<String>,
  pub state: Option<String>,
  pub city: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct ProfileStatus {
  pub is_empty: bool,
  pub is_bad: bool,
  pub is_forbidden: bool,
}


// Email
#[derive(Serialize, Debug)]
pub struct Sender {
  pub name: String,
  pub email: String,
}

impl Sender {
  pub fn new(name: &str, email: &str) -> Self {
    Sender {
      name: name.to_string(),
      email: email.to_string(),
    }
  }
}

#[derive(Serialize, Debug)]
pub struct Recipient {
  pub name: String,
  pub email: String,
}

impl Recipient {
  pub fn new(name: &str, email: &str) -> Self {
    Recipient {
      name: name.to_string(),
      email: email.to_string(),
    }
  }
}

#[derive(Serialize, Debug)]
pub struct BrevoEmail {
  pub sender: Sender,
  pub to: Vec<Recipient>,
  pub subject: String,
  #[serde(rename = "htmlContent")]
  pub html: String,
}

#[derive(Debug, Serialize)]
pub struct CategoryItem {
    pub id: i32,
    pub category: &'static str,
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// IMPL ///////////////////////////////////////////////////////////////////////////////////////////


// User Profile
impl ProfileData {
  pub fn validate_first_name(&self) -> Result<bool, NotearamaWebError> {
    if let Some(given) = &self.first_name {
      if given.len() > 64 {
        return Err(NotearamaWebError::Client( ClientError { error: "First Name must be 64 characters or less.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() } ));
      }

      if !given.chars().all(|c| c.is_alphabetic()) {
        return Err(NotearamaWebError::Client( ClientError { error: "First Name must contain only alphabetic characters.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() } ));
      }
      // true indicates that the field was set and is valid.
      return Ok(true);
    };
    // false indicates that this field was not set.
    Ok(false)
  }

  pub fn validate_last_name(&self) -> Result<bool, NotearamaWebError> {
    if let Some(surname) = &self.last_name {
      if surname.len() > 64 {
        return Err(NotearamaWebError::Client( ClientError { error: "Last Name must be 64 characters or less.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() } ));
      }

      if !surname.chars().all(|c| c.is_alphabetic()) {
        return Err(NotearamaWebError::Client( ClientError { error: "Last Name must contain only alphabetic characters.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() } ));
      }
      // true indicates that the field was set and is valid.
      return Ok(true);
    };
    // false indicates that this field was not set.
    Ok(false)
  }

  pub fn validate_phone(&self) -> Result<bool, NotearamaWebError> {
    let re = Regex::new(r"^\d{10,15}$").unwrap();  // Matches 10 to 15 digits
    
    if let Some(pn) = &self.phone {
      if !re.is_match(pn) {
        return Err(NotearamaWebError::Client( ClientError { error: "Phone number length and/or content is not valid.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() } ));
      }
      // true indicates that the field was set and is valid.
      return Ok(true);
    }
    // false indicates that this field was not set.
    Ok(false)
  }

  pub fn validate_mobile(&self) -> Result<bool, NotearamaWebError> {
    let re = Regex::new(r"^\d{10,15}$").unwrap();  // Matches 10 to 15 digits
    
    if let Some(mn) = &self.mobile {
      if !re.is_match(mn) {
        return Err(NotearamaWebError::Client( ClientError { error: "Mobile number length and/or content is not valid.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() } ));
      }
      // true indicates that the field was set and is valid.
      return Ok(true);
    }
    // false indicates that this field was not set.
    Ok(false)
  }

  pub fn validate_country(&self) -> Result<bool, NotearamaWebError> {
    if let Some(cty) = &self.country {
      let states_map = COUNTRY_STATES.as_ref();

      match states_map.get(cty) {
        Some(_) => {
          // country is set and valid.
          return Ok(true);
        },
        None => {
          // country is not valid.
          return Err(NotearamaWebError::Client( ClientError { error: "Country is not valid.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() }));
        },
      };
    }
    // country was not set.
    Ok(false)
  }

  pub fn validate_state(&self) -> Result<bool, NotearamaWebError> {
    if let Some(cty) = &self.country {
      let states_map = COUNTRY_STATES.as_ref();

      let states = match states_map.get(cty) {
        Some(v) => v.states.clone(),
        None => Vec::new(),
      };

      if let Some(st) = &self.state {
        for state in states {
          if &state == st {
            // state is valid.
            return Ok(true);
          }
        }
        // state was set but value is invalid.
        return Err(NotearamaWebError::Client( ClientError { error: "State is not valid.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() }));
      } else {
        // state field was not set.
        return Ok(false);
      }
    }

    // If state is set, but country is not, we got a problem!
    // This is impossible when sent from our client form...
    if let Some(_) = &self.state {
      // state was set but value is invalid.
      return Err(NotearamaWebError::Client( ClientError { error: "State is not valid.".to_string(), status: StatusCode::FORBIDDEN.as_u16() }));
    }
    // If both country and state are not set, pass.
    Ok(true)
  }

  pub fn validate_city(&self) -> Result<bool, NotearamaWebError> {
    if let Some(c) = &self.city {
      if c.len() > 96 {
        return Err(NotearamaWebError::Client( ClientError { error: "City must be 96 characters or less.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() } ));
      }

      if !c.chars().all(|c| c.is_alphabetic() || c == ' ') {
        return Err(NotearamaWebError::Client( ClientError { error: "City must contain only alphabetic characters.".to_string(), status: StatusCode::BAD_REQUEST.as_u16() } ));
      }
      // true indicates that the field was set and is valid.
      return Ok(true);
    };
    // false indicates that this field was not set.
    Ok(false)
  }

  pub fn validate_all(&self) -> (ProfileData, ProfileStatus) {
    let mut verdict = ProfileData { first_name: None, last_name: None, phone: None, mobile: None, country: None, state: None, city: None };
    let mut status = ProfileStatus {
      is_empty: true,
      is_bad: false,
      is_forbidden: false,
    };

    // first_name
    match &self.validate_first_name() {
      Ok(is_fn) => {
        if *is_fn {
          if let Some(fname) = &self.first_name {
            verdict.first_name = Some(fname.clone());
            status.is_empty = false;
          }
        }
      },
      Err(e) => {
        if let NotearamaWebError::Client(err) = e {
          verdict.first_name = Some(err.error.clone());
          status.is_bad = true;
        } else {
          status.is_bad = true;
        }
      },
    }

    // last_name
    match &self.validate_last_name() {
      Ok(is_ln) => {
        if *is_ln {
          if let Some(surname) = &self.last_name {
            verdict.last_name = Some(surname.clone());
            status.is_empty = false;
          }
        }
      },
      Err(e) => {
        if let NotearamaWebError::Client(err) = e {
          verdict.last_name = Some(err.error.clone());
          status.is_bad = true;
        } else {
          status.is_bad = true;
        }
      },
    }

    // phone
    match &self.validate_phone() {
      Ok(is_ph) => {
        if *is_ph {
          if let Some(phone) = &self.phone {
            verdict.phone = Some(phone.clone());
            status.is_empty = false;
          }
        }
      },
      Err(e) => {
        if let NotearamaWebError::Client(err) = e {
          verdict.phone = Some(err.error.clone());
          status.is_bad = true;
        } else {
          status.is_bad = true;
        }
      },
    }

    // mobile
    match &self.validate_mobile() {
      Ok(is_mb) => {
        if *is_mb {
          if let Some(mobile) = &self.mobile {
            verdict.mobile = Some(mobile.clone());
            status.is_empty = false;
          }
        }
      },
      Err(e) => {
        if let NotearamaWebError::Client(err) = e {
          verdict.mobile = Some(err.error.clone());
          status.is_bad = true;
        } else {
          status.is_bad = true;
        }
      },
    }

    // city
    match &self.validate_city() {
      Ok(is_cty) => {
        if *is_cty {
          if let Some(city) = &self.city {
            verdict.city = Some(city.clone());
            status.is_empty = false;
          }
        }
      },
      Err(e) => {
        if let NotearamaWebError::Client(err) = e {
          verdict.city = Some(err.error.clone());
          status.is_bad = true;
        } else {
          status.is_bad = true;
        }
      },
    }

    // country
    match &self.validate_country() {
      Ok(is_cy) => {
        if *is_cy {
          if let Some(country) = &self.country {
            verdict.country = Some(country.clone());
            status.is_empty = false;
          }
        }
      },
      Err(e) => {
        if let NotearamaWebError::Client(err) = e {
          verdict.country = Some(err.error.clone());
          status.is_bad = true;
        } else {
          status.is_bad = true;
        }
      },
    }

    // state
    match &self.validate_state() {
      Ok(is_st) => {
        if *is_st {
          if let Some(state) = &self.state {
            verdict.state = Some(state.clone());
            status.is_empty = false;
          }
        }
      },
      Err(e) => {
        if let NotearamaWebError::Client(err) = e {
          verdict.state = Some(err.error.clone());
          if err.error == "This should not be happening." {
            status.is_forbidden = true;
          } else {
            status.is_bad = true;
          }
        } else {
          status.is_bad = true;
        }
      },
    }
    
    (verdict, status)
  }
}


// Email
impl BrevoEmail {
  pub async fn send(&self, http: &Client) -> Result<(), NotearamaWebError> {
    // Serialize as JSON
    let body: String = serde_json::to_string(&self)?;

    #[cfg(test)]
    let (email_url, email_key) = {
        use std::env;
        use dotenv::dotenv;

        dotenv().ok();

        let url = env::var("BREVO_EMAIL_URL").expect("BREVO_EMAIL_URL not found in environment.");
        let key = env::var("BREVO_API_KEY").expect("BREVO_API_KEY not found in environment.");

        (Some(url), Some(key))
    };

    #[cfg(not(test))]
    let (email_url, email_key): (Option<String>, Option<String>) = (None, None);

    if let Some(url) = &email_url {
      if let Some(key) = &email_key {
        http.post(url)
          .header(ACCEPT, "application/json")
          .header("api-key", key)
          .header(CONTENT_TYPE, "application/json")
          .body(body)
          .send().await?;
      }
    } else {
      http.post(&(*BREVO_EMAIL_URL))
        .header(ACCEPT, "application/json")
        .header("api-key", &(*BREVO_API_KEY))
        .header(CONTENT_TYPE, "application/json")
        .body(body)
        .send().await?;
    }

    Ok(())
  }
}


///////////////////////////////////////////////////////////////////////////////////////////////////