mod data;
mod db;
mod config_env;
mod error;
mod handlers;
mod integration_tests;
mod metrics;
mod routes;
mod middleware;
mod state;
mod utilities;

use actix_files as fs;
use actix_web::{dev::Server, middleware::{from_fn, Compress, Logger}, web, App, HttpServer};
use dotenv::dotenv;
use futures::future;
use middleware::{
  cookies::cookies,
  metrics::update_metrics
};

use routes::{frontend_routes, utility_routes, oauth_routes, error_routes, evernote_routes, enex_routes};
use state::AppState;
use std::time::Duration;

use crate::middleware::error::ErrorRedirect;


#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Provide the environment to the global namespace
    dotenv().ok();

    // Adjust environment for logging
    // std::env::set_var("RUST_LOG", "info");
    //std::env::set_var("RUST_BACKTRACE", "1");
    env_logger::init();

    let state: web::Data<AppState> = web::Data::new(AppState::new().await.unwrap());

    // Clone to create 2 references of the AppState
    let web_state: web::Data<AppState> = state.clone();
    let cluster_state: web::Data<AppState> = state.clone();

    let web_server: Server = HttpServer::new(move || {
      let logger: Logger = Logger::default();

      App::new()
        // .wrap(cors)
        .wrap(ErrorRedirect)
        .wrap(logger)
        .wrap(Compress::default())
        .wrap(from_fn(update_metrics))
        .wrap(from_fn(cookies))
        .app_data(web_state.clone())
        .service(
          fs::Files::new("/static", "./static")
            .use_etag(true)
            .use_last_modified(true)
            .prefer_utf8(true)
        )
        .configure(frontend_routes)
        .configure(oauth_routes)
        .configure(error_routes)
        .configure(evernote_routes)
        .configure(enex_routes)
      })
      .bind("0.0.0.0:6001")?
      .keep_alive(Duration::from_secs(60)) // 60 is the AWS ALB timeout
      .run();

    let cluster_server: Server = HttpServer::new(move || App::new()
        .app_data(cluster_state.clone())
        .configure(utility_routes)
      )
      .bind("0.0.0.0:10254")?
      .keep_alive(Duration::from_secs(60)) // 60 is the AWS ALB timeout
      .run();

    future::try_join(web_server, cluster_server).await?;
    
    Ok(())
}