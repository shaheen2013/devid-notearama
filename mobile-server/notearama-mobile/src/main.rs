mod error;
mod handlers;
mod metrics;
mod routes;

use actix_web::{App, HttpServer, web};
use routes::{frontend_routes, utility_routes};
use tera::Tera;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let tera: web::Data<Tera>  = web::Data::new(Tera::new("templates/**/*.html").unwrap());

    let app = move || App::new()
      .app_data(tera.clone())
      .configure(frontend_routes)
      .configure(utility_routes);

    HttpServer::new(app)
    .bind("0.0.0.0:8001")?
    .run()
    .await
}
