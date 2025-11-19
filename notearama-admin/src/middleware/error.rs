use actix_web::{
  dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform}, web, Error, HttpRequest, HttpResponse, Result
};
use futures::future::{ok, Ready};
use std::future::Future;
use std::pin::Pin;
use actix_web::body::MessageBody;

use crate::{handlers::errors::internal_server, state::AppState}; // Ensure MessageBody is in scope

// This is the middleware factory
pub struct ErrorRedirect;

impl<S> Transform<S, ServiceRequest> for ErrorRedirect
where
  S: Service<ServiceRequest, Response = ServiceResponse, Error = Error> + 'static,
{
  type Response = ServiceResponse;
  type Error = Error;
  type InitError = ();
  type Transform = ErrorRedirectMiddleware<S>;
  type Future = Ready<Result<Self::Transform, Self::InitError>>;

  fn new_transform(&self, service: S) -> Self::Future {
      ok(ErrorRedirectMiddleware { service })
  }
}

// This is the actual middleware
pub struct ErrorRedirectMiddleware<S> {
  service: S,
}

impl<S> Service<ServiceRequest> for ErrorRedirectMiddleware<S>
where
  S: Service<ServiceRequest, Response = ServiceResponse, Error = Error> + 'static,
{
  type Response = ServiceResponse;
  type Error = Error;
  type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>>>>;

  forward_ready!(service);

  fn call(&self, req: ServiceRequest) -> Self::Future {
      let fut = self.service.call(req);

      Box::pin(async move {
          let res = fut.await?;

          // Check if the response status code indicates a server error
          if res.status().is_server_error() {
            let request: HttpRequest = res.request().clone();
            let path: &str = request.path();

            if path == "/errors/500" {
              // Pass through, so we do not get an infinite loop.
              let mapped_res = res.map_body(|_head, b| b.boxed());
              Ok(mapped_res)
            } else {
              if let Some(state) = request.app_data::<web::Data<AppState>>() {
                let response: HttpResponse = internal_server(state.clone()).await?;
                return Ok(ServiceResponse::new(request, response));
              } else {
                // Redirect to custom error page, explicitly creating a ServiceResponse with BoxBody
                let response = HttpResponse::Found()
                    .append_header(("Location", "/errors/500"))
                    .finish();
                return Ok(ServiceResponse::new(request, response));
              }
            }
          } else {
              // If no error, explicitly convert the original response body to BoxBody
              let mapped_res = res.map_body(|_head, b| b.boxed());
              Ok(mapped_res)
          }
      })
  }
}