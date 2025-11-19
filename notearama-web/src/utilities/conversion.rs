use chrono::{DateTime, NaiveDateTime, Utc};

use crate::error::NotearamaWebError;


// FUNCTIONS //////////////////////////////////////////////////////////////////////////////////////


pub fn millis_to_timestamp(millis: u64) -> Result<NaiveDateTime, NotearamaWebError> {
    let secs: i64 = (millis / 1000) as i64;
    let nsecs: u32 = ((millis % 1000) * 1_000_000) as u32;
    let ts_opt: Option<DateTime<Utc>> = DateTime::from_timestamp(secs, nsecs);

    if let Some(ts) = ts_opt {
      Ok(ts.naive_utc())
    } else {
      Err(NotearamaWebError::ActixServer("chrono could not convert u64 into a valid timestamp.".to_string()))
    }
}


///////////////////////////////////////////////////////////////////////////////////////////////////