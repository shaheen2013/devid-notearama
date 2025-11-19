mod error;
mod handlers;
mod metrics;
mod routes;

use actix_web::{App, HttpServer, dev::Server};
use futures::future;
use routes::{frontend_routes, utility_routes};

#[actix_web::main]
async fn main() -> std::io::Result<()> {

    let web_app = move || App::new()
      .configure(frontend_routes);

    let cluster_app = move || App::new()
      .configure(utility_routes);

    let web_server: Server = HttpServer::new(web_app)
      .bind("0.0.0.0:3001")?
      .run();

    let cluster_server: Server = HttpServer::new(cluster_app)
      .bind("0.0.0.0:10254")?
      .run();

    future::try_join(web_server, cluster_server).await?;

  Ok(())
}
