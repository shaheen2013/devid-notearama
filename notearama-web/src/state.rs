use num_cpus;
use sqlx::{Pool, Postgres};
use sqlx::postgres::PgPoolOptions;
use redis::Client;
use reqwest::Client as ReqwestClient;
use std::sync::{Arc, Mutex, atomic::AtomicU64};
use tera::Tera;


use crate::config_env::DATABASE_URL;
use crate::error::NotearamaWebError;
use crate::metrics::Metrics;
use crate::utilities::redis_utils::get_redis_client;
use crate::utilities::antivirus::ClamavSocket;
use crate::utilities::aws_s3::S3Client;
use crate::utilities::enex_streaming::{EnexJobQueue, EnexWorker, ProcessingProgress};
use tokio::sync::mpsc;


#[derive(Clone)]
pub struct AppState {
  pub antivirus: ClamavSocket,
  pub aws_s3: S3Client,
  pub http: ReqwestClient,
  pub metrics: Metrics,
  pub pg_pool: Pool<Postgres>,
  pub redis_client: Arc<Client>,
  pub tera: Tera,
  pub enex_job_queue: EnexJobQueue,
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
      enex_jobs_queued: Arc::new(AtomicU64::new(0)),
      enex_jobs_processed: Arc::new(AtomicU64::new(0)),
      enex_jobs_failed: Arc::new(AtomicU64::new(0)),
      enex_worker_active: Arc::new(AtomicU64::new(0)),
    };

    // Get vm cpus.
    let pool_size: u32 = (num_cpus::get_physical() * 2) as u32;
    // Initialize postgres connection pool.
    let pg_pool: sqlx::Pool<sqlx::Postgres> = PgPoolOptions::new()
    .max_connections(pool_size)
    .connect(&(*DATABASE_URL)).await?;

    // Initialize Redis client.
    let redis_client: Arc<Client> = get_redis_client()?;
    // Initialize Tera template engine.
    let tera: Tera = Tera::new("templates/**/*.html")?;

    // Create an instance of the SocketAddr for connections to antivirus server.
    let antivirus: ClamavSocket = ClamavSocket::new().await?;
    
    // Test ClamAV connectivity at startup - fail fast if unreachable
    println!("🔍 Testing ClamAV connectivity...");
    antivirus.test_connectivity().await?;

    // Create ENEX job queue and worker with metrics
    let (mut enex_job_queue, job_receiver) = EnexJobQueue::new();
    enex_job_queue = enex_job_queue.with_metrics(Arc::new(metrics.clone()));
    let (mut worker, progress_receiver) = EnexWorker::new(job_receiver);
    worker = worker.with_metrics(Arc::new(metrics.clone()));
    
    // Start the worker in the background
    let state_for_worker = Arc::new(AppState {
      antivirus: antivirus.clone(),
      aws_s3: S3Client::new().await,
      http: ReqwestClient::new(),
      metrics: metrics.clone(),
      pg_pool: pg_pool.clone(),
      redis_client: redis_client.clone(),
      tera: tera.clone(),
      enex_job_queue: enex_job_queue.clone(),
    });
    
    tokio::spawn(async move {
        println!("ENEX: Starting background worker...");
        worker.start_worker(state_for_worker).await;
        println!("ENEX: Background worker stopped");
    });

    // Start progress receiver handler
    let pg_pool_for_progress = pg_pool.clone();
    tokio::spawn(async move {
        println!("ENEX: Starting progress receiver...");
        Self::handle_progress_updates(progress_receiver, pg_pool_for_progress).await;
        println!("ENEX: Progress receiver stopped");
    });

    Ok(AppState {
      antivirus,
      aws_s3: S3Client::new().await,
      http: ReqwestClient::new(),
      metrics,
      pg_pool,
      redis_client,
      tera,
      enex_job_queue,
    })
  }

  async fn handle_progress_updates(
    mut progress_receiver: mpsc::UnboundedReceiver<ProcessingProgress>,
    pg_pool: Pool<Postgres>,
  ) {
    use crate::db::query::update_enex_processing_progress;
    use crate::db::model::EnexProcessingProgress;
    
    while let Some(progress) = progress_receiver.recv().await {
      println!("ENEX: Received progress update for import_id: {} - Status: {:?}, Notes: {}", 
               progress.import_id, progress.status, progress.notes_processed);
      
      // Convert ProcessingProgress to EnexProcessingProgress
      let db_progress = EnexProcessingProgress {
        import_id: progress.import_id,
        status: format!("{:?}", progress.status),
        notebooks_processed: progress.notebooks_processed as i32,
        notes_processed: progress.notes_processed as i32,
        total_notebooks: progress.total_notebooks.map(|v| v as i32),
        total_notes: progress.total_notes.map(|v| v as i32),
        current_notebook: progress.current_notebook,
        error_message: progress.error_message,
        started_at: progress.started_at,
        updated_at: progress.updated_at,
      };
      
      // Update progress in database
      if let Err(e) = update_enex_processing_progress(&pg_pool, &progress.import_id, &db_progress).await {
        eprintln!("ENEX: Failed to update progress for import_id {}: {:?}", progress.import_id, e);
      }
    }
  }
}


// FUNCTIONS //////////////////////////////////////////////////////////////////////////////////////


///////////////////////////////////////////////////////////////////////////////////////////////////