use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Clone)]
pub struct Metrics {
  pub histogram: [f64; 9],
  pub buckets: Arc<Mutex<[u64; 9]>>,
  pub requests_total: Arc<AtomicU64>,
  pub http_400_total: Arc<AtomicU64>,
  pub http_500_total: Arc<AtomicU64>,
  pub enex_jobs_queued: Arc<AtomicU64>,
  pub enex_jobs_processed: Arc<AtomicU64>,
  pub enex_jobs_failed: Arc<AtomicU64>,
  pub enex_worker_active: Arc<AtomicU64>,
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

  pub fn update_enex_jobs_queued(&self) {
    self.enex_jobs_queued.fetch_add(1, Ordering::SeqCst);
  }

  pub fn update_enex_jobs_processed(&self) {
    self.enex_jobs_processed.fetch_add(1, Ordering::SeqCst);
  }

  pub fn update_enex_jobs_failed(&self) {
    self.enex_jobs_failed.fetch_add(1, Ordering::SeqCst);
  }

  pub fn set_enex_worker_active(&self, active: bool) {
    if active {
      self.enex_worker_active.store(1, Ordering::SeqCst);
    } else {
      self.enex_worker_active.store(0, Ordering::SeqCst);
    }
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

  pub fn get_enex_jobs_queued(&self) -> u64 {
    self.enex_jobs_queued.load(Ordering::Relaxed)
  }

  pub fn get_enex_jobs_processed(&self) -> u64 {
    self.enex_jobs_processed.load(Ordering::Relaxed)
  }

  pub fn get_enex_jobs_failed(&self) -> u64 {
    self.enex_jobs_failed.load(Ordering::Relaxed)
  }

  pub fn get_enex_worker_active(&self) -> u64 {
    self.enex_worker_active.load(Ordering::Relaxed)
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

    let enex_jobs_queued: String = format!(
      "# HELP enex_jobs_queued Number of ENEX jobs queued for processing\n\
       # TYPE enex_jobs_queued counter\n\
       enex_jobs_queued {}\n",
       self.get_enex_jobs_queued()
    );

    let enex_jobs_processed: String = format!(
      "# HELP enex_jobs_processed Number of ENEX jobs successfully processed\n\
       # TYPE enex_jobs_processed counter\n\
       enex_jobs_processed {}\n",
       self.get_enex_jobs_processed()
    );

    let enex_jobs_failed: String = format!(
      "# HELP enex_jobs_failed Number of ENEX jobs that failed processing\n\
       # TYPE enex_jobs_failed counter\n\
       enex_jobs_failed {}\n",
       self.get_enex_jobs_failed()
    );

    let enex_worker_active: String = format!(
      "# HELP enex_worker_active Whether the ENEX background worker is active (1=active, 0=inactive)\n\
       # TYPE enex_worker_active gauge\n\
       enex_worker_active {}\n",
       self.get_enex_worker_active()
    );
  
    let mut metrics: String = format!("{}{}{}{}{}{}{}", requests_total, http_400_total, http_500_total, enex_jobs_queued, enex_jobs_processed, enex_jobs_failed, enex_worker_active);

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