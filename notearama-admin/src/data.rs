use once_cell::sync::Lazy;
use reqwest::{header::{ACCEPT, CONTENT_TYPE}, Client};
use serde::{Deserialize, Serialize};
use std::{
  collections::{HashMap,HashSet},
  io::Read,
  fs::File, path::Path,
  sync::Arc
};
use uuid::Uuid;

//use crate::{config_env::{BREVO_API_KEY, BREVO_EMAIL_URL}, db::model::CreateAdmin, error::{ClientError, NotearamaWebError}, state, utilities::validations::{validate_email, validate_phone_number}};
use crate::{config_env::{BREVO_API_KEY, BREVO_EMAIL_URL}, db::model::CreateAdmin, error::{NotearamaWebError}, utilities::validations::{validate_email, validate_phone_number}};



// CONSTANTS //////////////////////////////////////////////////////////////////////////////////////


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



///////////////////////////////////////////////////////////////////////////////////////////////////


// ENUMS //////////////////////////////////////////////////////////////////////////////////////////

#[derive(Debug)]
pub enum CreatingAdmin {
  Admin(CreateAdmin),
  Error(ErrorsCreateAdmin),
}

///////////////////////////////////////////////////////////////////////////////////////////////////


// STRUCTS ////////////////////////////////////////////////////////////////////////////////////////


#[derive(Debug, Serialize, Deserialize)]
pub struct AdminSession {
  pub id: Uuid,
  pub csrf: String,
  pub user_agents: Vec<String>,
  pub location: Vec<String>,
  pub ips: Vec<String>,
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
pub struct Recipient {
  pub name: String,
  pub email: String,
}

#[derive(Serialize, Debug)]
pub struct Sender {
  pub name: String,
  pub email: String,
}


#[derive(Serialize, Debug)]
pub struct BrevoEmail {
  pub sender: Sender,
  pub to: Vec<Recipient>,
  pub subject: String,
  #[serde(rename = "htmlContent")]
  pub html: String,
}


#[derive(Serialize, Deserialize, Debug)]
pub struct ClientSuccess {
  pub msg: String,
}

#[derive(Serialize, Debug)]
pub struct FetchApiRedirect {
  pub location: String,
}

#[derive(Deserialize, Debug)]
pub struct States {
  pub states: Vec<String>,
}


#[derive(Debug, Deserialize)]
pub struct SubmissionCreateAdmin {
  pub role: Option<i32>,
  pub email: Option<String>,
  pub first_name: Option<String>,
  pub last_name: Option<String>,
  pub phone: Option<String>,
  pub mobile: Option<String>,
  pub country: Option<String>,
  pub state: Option<String>,
  pub city: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ErrorsCreateAdmin {
  pub role: Option<String>,
  pub email: Option<String>,
  pub first_name: Option<String>,
  pub last_name: Option<String>,
  pub phone: Option<String>,
  pub mobile: Option<String>,
  pub country: Option<String>,
  pub state: Option<String>,
  pub city: Option<String>,
}


#[derive(Debug, Deserialize)]
pub struct SearchUserByEmail {
  pub email: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SubmissionsBeingReviewed {
  pub map: HashMap<String, HashSet<Uuid>>,
}

#[derive(Debug, Deserialize)]
pub struct NoteId {
  pub id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct UserToSubmission {
  pub email: String,
  pub fullname: String,
}

#[derive(Debug, Serialize)]
pub struct NoteToRender {
  pub id: String,
  pub title: String,
  pub content: String,
  pub css: String,
}

#[derive(Debug, Deserialize)]
pub struct SubmissionRejection {
  pub title: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ApprovalData {
  pub id: Option<i32>,
  pub featured: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct CategoryItem {
    pub id: i32,
    pub category: &'static str,
}


#[derive(Debug, Serialize)]
pub struct CategoryUpdated {
    pub category: &'static str,
}

#[derive(Debug)]
pub struct Categories {
  pub map: HashMap<&'static str, i32>,
}

#[derive(Debug, Deserialize)]
pub struct CategoryForUpdate {
  pub id: i32,
}


#[derive(Debug, Deserialize)]
pub struct SearchNotebooksByTitle {
  pub title: Option<String>,
}



///////////////////////////////////////////////////////////////////////////////////////////////////


// IMPL ///////////////////////////////////////////////////////////////////////////////////////////


impl Recipient {
  pub fn new(name: &str, email: &str) -> Self {
    Recipient {
      name: name.to_string(),
      email: email.to_string(),
    }
  }
}

impl Sender {
  pub fn new(name: &str, email: &str) -> Self {
    Sender {
      name: name.to_string(),
      email: email.to_string(),
    }
  }
}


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

impl SubmissionCreateAdmin {
  pub fn to_owned(&self) -> Result<CreatingAdmin, NotearamaWebError> {
    let countries = COUNTRIES.as_ref();
    let states_map = COUNTRY_STATES.as_ref();


    let mut errors: ErrorsCreateAdmin = ErrorsCreateAdmin {
      role: None, email: None, first_name: None, last_name: None, phone: None, mobile: None, country: None, state: None, city: None,
    };

    let mut has_errors: bool = false;

    let role = match &self.role {
      Some(role) => {
        if *role == 1 || *role == 2 {
          *role
        } else {
          errors.role = Some("role value is invalid.".to_string());
          has_errors = true;
          -1
        }
      },
      None => {
        errors.role = Some("role is required.".to_string());
        has_errors = true;
        -1
      },
    };

    let email = match &self.email {
      Some(email) => {
        if validate_email(email) {
          email.clone()
        } else {
          errors.email = Some("email is invalid.".to_string());
          has_errors = true;
          "".to_string()
        }
      },
      None => {
        errors.email = Some("email is required.".to_string());
        has_errors = true;
        "".to_string()
      },
    };

    let first_name = match &self.first_name {
      Some(fname) => {
        if fname.len() <= 64 {
          fname.clone()
        } else {
          errors.first_name = Some("first_name must have a maximum of 64 characters.".to_string());
          has_errors = true;
          "".to_string()
        }
      },
      None => {
        errors.first_name = Some("first_name is required.".to_string());
        has_errors = true;
        "".to_string()
      },
    };

    let last_name = match &self.last_name {
      Some(lname) => {
        if lname.len() <= 64 {
          lname.clone()
        } else {
          errors.last_name = Some("last_name must have a maximum of 64 characters.".to_string());
          has_errors = true;
          "".to_string()
        }
      },
      None => {
        errors.last_name = Some("last_name is required.".to_string());
        has_errors = true;
        "".to_string()
      },
    };

    let phone = match &self.phone {
      Some(phone) => {
        if validate_phone_number(phone)? {
          phone.clone()
        } else {
          errors.phone = Some("phone number is invalid.".to_string());
          has_errors = true;
          "".to_string()
        }
      },
      None => {
        // NOT an error, as phone number is not required.
        "".to_string()
      },
    };

    let mobile = match &self.mobile {
      Some(mobile) => {
        if validate_phone_number(mobile)? {
          mobile.clone()
        } else {
          errors.mobile = Some("mobile number is invalid.".to_string());
          has_errors = true;
          "".to_string()
        }
      },
      None => {
        errors.mobile = Some("mobile number is required.".to_string());
        has_errors = true;
        "".to_string()
      },
    };

    let country = match &self.country {
      Some(country) => {
        let mut is_valid_country: bool = false;
        for cntry in countries {
          if cntry == country {
            is_valid_country = true;
          }
        }

        if is_valid_country {
          country.clone()
        } else {
          errors.country = Some("invalid country given.".to_string());
          has_errors = true;
          "".to_string()
        }
      },
      None => {
        errors.country = Some("country is required.".to_string());
        has_errors = true;
        "".to_string()
      },
    };

    let state = match &self.state {
      Some(st) => {
        let mut is_valid_state: bool = false;
        let mut return_value: String = "".to_string();

        if country.len() > 0 {
          let states = match states_map.get(&country) {
            Some(s) => {
              s
            },
            None => {
              let no_states: Vec<String> = Vec::new();
              &States { states: no_states }
            },
          };

          if states.states.len() > 0 {
            for state in &states.states {
              if state == st {
                is_valid_state = true;
              }
            }

            if is_valid_state {
              return_value = st.clone();
            } else {
              errors.state = Some("invalid state given.".to_string());
              has_errors = true;
              return_value = "".to_string();
            }
          } else {
            errors.state = Some("invalid state given.".to_string());
            has_errors = true;
            return_value = "".to_string();
          }
          return_value
        } else {
          errors.state = Some("invalid state given.".to_string());
          has_errors = true;
          "".to_string()
        }
      },
      None => {
        errors.last_name = Some("state is required.".to_string());
        has_errors = true;
        "".to_string()
      },
    };

    let city = match &self.city {
      Some(cty) => {
        if cty.len() <= 64 {
          cty.clone()
        } else {
          errors.city = Some("city must have a maximum of 64 characters.".to_string());
          has_errors = true;
          "".to_string()
        }
      },
      None => {
        errors.city = Some("city is required.".to_string());
        has_errors = true;
        "".to_string()
      },
    };

    if has_errors {
      return Ok(CreatingAdmin::Error(errors));
    } else {
      return Ok(CreatingAdmin::Admin(CreateAdmin {
        role,
        email,
        first_name,
        last_name,
        phone,
        mobile,
        country,
        state,
        city, 
      }))
    }
  }
}

impl SubmissionRejection {
  pub fn get_title(&self) -> Result<String, NotearamaWebError> {
    match &self.title {
      Some(t) => Ok(t.clone()),
      None => Err(NotearamaWebError::ActixServer("SubmissionRejection::get_title -> Client provided no title".to_string()))
    }
  }
}

impl ApprovalData {
  pub fn get_id_owned(&self) -> i32 {
    match &self.id {
      Some(id) => *id,
      None => -1,
    }
  }

  pub fn get_featured(&self) -> bool {
    match self.featured {
      Some(f) => f,
      None => false,
    }
  }
}


impl Categories {
  pub fn new() -> Self {
    let map: HashMap<&'static str, i32> = HashMap::from([
        ("Animals", 1),
        ("Architecture", 2),
        ("Art & Design", 3),
        ("Automotive", 4),
        ("Business", 5),
        ("Education", 6),
        ("Entertainment", 7),
        ("Fashion", 8),
        ("Finance", 9),
        ("Fitness", 10),
        ("Food & Drink", 11),
        ("History", 12),
        ("Health & Beauty", 13),
        ("Home & Garden", 14),
        ("How-To/DIY", 15),
        ("Lifestyle", 16),
        ("Literature", 17),
        ("Music", 18),
        ("Nature", 19),
        ("Politics", 20),
        ("Religion & Spirituality", 21),
        ("Science", 22),
        ("Sports", 23),
        ("Technology", 24),
        ("Travel", 25),
    ]);

    Categories { map }
  }
}


///////////////////////////////////////////////////////////////////////////////////////////////////