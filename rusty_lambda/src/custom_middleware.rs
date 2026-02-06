use axum::{http::Request, middleware::Next};
use http::StatusCode;
use rusty_lambda::{ApiError, ApiResponse, Message};
use lambda_runtime::tracing::{debug, info};
use axum::response::Response;

pub async fn hello_world_middlware(
    req: Request<axum::body::Body>,
    next: Next
) -> Result<Response, StatusCode> {
  let headers = req.headers();
  for (name, value) in headers.iter() {
    info!("{}: {:?}", name, value);
  }


    Ok(next.run(req).await)

}