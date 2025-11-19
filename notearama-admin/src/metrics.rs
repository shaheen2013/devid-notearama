use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Clone, Debug)]
pub struct Metrics {
  pub histogram: [f64; 9],
  pub buckets: Arc<Mutex<[u64; 9]>>,
  pub requests_total: Arc<AtomicU64>,
  pub http_400_total: Arc<AtomicU64>,
  pub http_500_total: Arc<AtomicU64>,
}

impl Metrics {
  pub fn update_buckets(&self, duration: f64) {
    let mut buckets: MutexGuard<'_, [u64; 9]> = self.buckets.lock().unwrap();
    for (i, &bucket) in self.histogram.iter().enumerate() {
      if duration <= bucket {
          // Update all buckets that are greater than or equal to the duration

          for j in i..buckets.len() {
            if buckets[j] > 0 {
              buckets[j] += 1;
            } else {
              buckets[j] = 1;
            }
          }
          println!("CURRENT BUCKETS: {:?}", buckets);
          return;
      }
    }
  }

  pub fn update_requests_total(&self) {
    self.requests_total.fetch_add(1, Ordering::SeqCst);
  }

  pub fn update_http_400_total(&self) {
    self.http_400_total.fetch_add(1, Ordering::SeqCst);
  }

  pub fn update_http_500_total(&self) {
    self.http_500_total.fetch_add(1, Ordering::SeqCst);
  }

  pub fn get_http_400_total(&self) -> u64 {
    self.http_400_total.load(Ordering::Relaxed)
  }

  pub fn get_http_500_total(&self) -> u64 {
    self.http_500_total.load(Ordering::Relaxed)
  }

  pub fn get_requests_total(&self) -> u64 {
    self.requests_total.load(Ordering::Relaxed)
  }

  pub fn report_metrics(&self) -> String {
    let requests_total: String = format!(
      "# HELP requests_total Number of requests to this server\n\
       # TYPE requests_total counter\n\
       requests_total {}\n",
       self.get_requests_total()
    );
  
    let http_400_total: String = format!(
      "# HELP http_400_total Number of requests returning an HTTP 400\n\
       # TYPE http_400_total counter\n\
       http_400_total {}\n",
       self.get_http_400_total()
    );
  
    let http_500_total: String = format!(
      "# HELP http_500_total Number of requests returning an HTTP 500\n\
       # TYPE http_500_total counter\n\
       http_500_total {}\n",
       self.get_http_500_total()
    );
  
    let mut metrics: String = format!("{}{}{}", requests_total, http_400_total, http_500_total);

    let buckets = self.buckets.lock().unwrap();

    if buckets.len() > 0 { // If metrics are scraped before requests arrive there will be an index error.
      for (i, bucket) in self.histogram.iter().enumerate() {
        metrics.push_str(&format!(
            "http_request_duration_seconds_bucket{{le=\"{}\"}} {}\n",
            bucket, buckets[i]
        ));
      }
    }

    metrics
  }
}

























// pub fn incr_metric_requests_total() {
//   REQUESTS_TOTAL.fetch_add(1, Ordering::SeqCst);
// }

// pub fn get_metric_requests_total() -> u64 {
//   REQUESTS_TOTAL.load(Ordering::Relaxed)
// }

// pub fn incr_400_requests_total() {
//   HTTP_400_TOTAL.fetch_add(1, Ordering::SeqCst);
// }

// pub fn get_400_requests_total() -> u64 {
//   HTTP_400_TOTAL.load(Ordering::Relaxed)
// }

// pub fn incr_500_requests_total() {
//   HTTP_500_TOTAL.fetch_add(1, Ordering::SeqCst);
// }

// pub fn get_500_requests_total() -> u64 {
//   HTTP_500_TOTAL.load(Ordering::Relaxed)
// }

// pub fn report_metrics() -> String {
//   let requests_total: String = format!(
//     "# HELP requests_total Number of requests to this server\n\
//      # TYPE requests_total counter\n\
//      requests_total {}\n",
//      get_metric_requests_total()
//   );

//   let http_400_total: String = format!(
//     "# HELP http_400_total Number of requests returning an HTTP 400\n\
//      # TYPE http_400_total counter\n\
//      http_400_total {}\n",
//      get_400_requests_total()
//   );

//   let http_500_total: String = format!(
//     "# HELP http_500_total Number of requests returning an HTTP 500\n\
//      # TYPE http_500_total counter\n\
//      http_500_total {}\n",
//      get_500_requests_total()
//   );

//   format!("{}{}{}", requests_total, http_400_total, http_500_total)
// }