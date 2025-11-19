use bytes::Bytes;
use num_cpus;
use redis::aio::MultiplexedConnection;
use sqlx::{Pool, Postgres};
use sqlx::postgres::PgPoolOptions;
use redis::Client;
use redis::AsyncCommands;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::sync::atomic::AtomicU64;
use tera::Tera;
use reqwest::Client as ReqwestClient;
use uuid::Uuid;


use crate::data::SubmissionsBeingReviewed;
use crate::error::NotearamaWebError;
use crate::metrics::Metrics;
use crate::utilities::redis_utils::get_redis_client;
use crate::config_env::DATABASE_URL;
use crate::utilities::aws_s3::S3Client;

#[derive(Clone)]
pub struct AppState {
  pub aws_s3: S3Client,
  pub http: ReqwestClient,
  pub metrics: Metrics,
  pub pg_pool: Pool<Postgres>,
  pub redis_client: Arc<Client>,
  pub tera: Tera,
}

impl AppState {
  pub async fn new() -> Result<Self, NotearamaWebError> {
    // Initialize metrics.
    let histogram: [f64; 9] = [0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5];
    let buckets: [u64; 9] = [0,0,0,0,0,0,0,0,0]; 
    let metrics: Metrics = Metrics {
      histogram,
      buckets: Arc::new(Mutex::new(buckets)),
      requests_total: Arc::new(AtomicU64::new(0)),
      http_400_total: Arc::new(AtomicU64::new(0)),
      http_500_total: Arc::new(AtomicU64::new(0)),
    };

    // Obtain number of logical threads for machine.
    let pool_size: u32 = (num_cpus::get_physical() * 2) as u32;
    println!("POOL SIZE: {}", pool_size);
    // Initialize postgres connection pool.
    let pg_pool: sqlx::Pool<sqlx::Postgres> = PgPoolOptions::new()
    .max_connections(pool_size)
    .connect(&(*DATABASE_URL)).await?;

    // Initialize Redis client.
    let redis_client: Arc<Client> = get_redis_client()?;
    // Store the SubmissionsBeingReviewed struct.
    let mut redis_connection: MultiplexedConnection = redis_client.get_multiplexed_async_connection().await?;
    let has_submissions_tracker: bool = redis_connection.exists("admin_submissions_tracker").await?;

    if !has_submissions_tracker {
      let map: HashMap<String, HashSet<Uuid>> = HashMap::new();
      let submissions_tracker: SubmissionsBeingReviewed = SubmissionsBeingReviewed {
        map,
      };

      let json_tracker = serde_json::to_string(&submissions_tracker)?;
      let bin_tracker: &[u8] = &Bytes::from(json_tracker);
      let _: () = redis_connection.set_ex("admin_submissions_tracker", bin_tracker, 7200).await?;
    }


    // Initialize Tera template engine.
    let tera: Tera = Tera::new("templates/**/*.html")?;


    Ok(AppState {
      aws_s3: S3Client::new().await,
      http: ReqwestClient::new(),
      metrics,
      pg_pool,
      redis_client,
      tera,
    })
  }
}