use std::sync::atomic::{AtomicU64, Ordering};
use once_cell::sync::Lazy;

pub static REQUESTS_TOTAL: Lazy<AtomicU64> = Lazy::new(|| AtomicU64::new(0));
pub static HTTP_400_TOTAL: Lazy<AtomicU64> = Lazy::new(|| AtomicU64::new(0));
pub static HTTP_500_TOTAL: Lazy<AtomicU64> = Lazy::new(|| AtomicU64::new(0));

pub fn incr_metric_requests_total() {
  REQUESTS_TOTAL.fetch_add(1, Ordering::SeqCst);
}

pub fn get_metric_requests_total() -> u64 {
  REQUESTS_TOTAL.load(Ordering::Relaxed)
}

pub fn incr_400_requests_total() {
  HTTP_400_TOTAL.fetch_add(1, Ordering::SeqCst);
}

pub fn get_400_requests_total() -> u64 {
  HTTP_400_TOTAL.load(Ordering::Relaxed)
}

pub fn incr_500_requests_total() {
  HTTP_500_TOTAL.fetch_add(1, Ordering::SeqCst);
}

pub fn get_500_requests_total() -> u64 {
  HTTP_500_TOTAL.load(Ordering::Relaxed)
}

pub fn report_metrics() -> String {
  let requests_total: String = format!(
    "# HELP requests_total Number of requests to this server\n\
     # TYPE requests_total counter\n\
     requests_total {}\n",
     get_metric_requests_total()
  );

  let http_400_total: String = format!(
    "# HELP http_400_total Number of requests returning an HTTP 400\n\
     # TYPE http_400_total counter\n\
     http_400_total {}\n",
     get_400_requests_total()
  );

  let http_500_total: String = format!(
    "# HELP http_500_total Number of requests returning an HTTP 500\n\
     # TYPE http_500_total counter\n\
     http_500_total {}\n",
     get_500_requests_total()
  );

  format!("{}{}{}", requests_total, http_400_total, http_500_total)
}