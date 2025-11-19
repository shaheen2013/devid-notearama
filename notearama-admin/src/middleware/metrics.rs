use actix_web::{
  body::MessageBody,
  dev::{ServiceRequest, ServiceResponse},
  Error,
  middleware::Next,
  web,
};
use std::time::Instant;

use crate::error::NotearamaWebError;
use crate::state::AppState;

pub async fn update_metrics(req: ServiceRequest, svc: Next<impl MessageBody>)->  Result<ServiceResponse<impl MessageBody>, Error> {
  // Pre-process request
  // Set a timer to measure the execution time from here until the handler returns.
  let start:Instant = Instant::now();

  let state: web::Data<AppState> = req
  .app_data::<web::Data<AppState>>()
  .cloned()
  .ok_or_else(|| NotearamaWebError::ActixServer("Application State Data not found.".to_string()))?;

    // Upddate the requests counter.
  state.metrics.update_requests_total();

  // Call handler function
  let res = svc.call(req).await?;

  // Set the request duration in the histogram bucket(s).
  let duration: f64 = start.elapsed().as_secs_f64();
  println!("DURATION: {}", duration);
  state.metrics.update_buckets(duration);

  Ok(res)
}

