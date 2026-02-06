use lambda_runtime::tracing::{Level, debug, error, event, info, warn};
use rusty_lambda::{ApiError, ApiResponse, Message};
use rusty_lambda::AppState;
use std::sync::Arc;

use axum::{Router, routing::get,extract::State};

async fn health_check(
    State(state): State<Arc<AppState>>
) -> Result<ApiResponse, ApiError> {
    event!(Level::INFO, "Health Check Started");
    info!("Starting health check");
    info!("App State counter: {}", state.counter.load(std::sync::atomic::Ordering::SeqCst));
    let message = Message {
        message: "Server Ok".to_string(),
    };
    Ok(ApiResponse::OK(message))
}

async fn bad_health_check() -> Result<ApiResponse, ApiError> {
    Err(ApiError::InternalServerError)
}

pub fn health_router() -> Router<Arc<AppState>>
{
    Router::new()
        .route("/health", get(health_check))
        .route("/bad", get(bad_health_check))

}
