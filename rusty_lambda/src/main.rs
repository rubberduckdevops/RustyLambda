mod health;
mod custom_middleware;
use std::sync::Arc;
use std::sync::atomic::AtomicI32;
use std::sync::Mutex;
use axum::Router;
use lambda_http::{Error, run};
use lambda_runtime::tracing::{Level, event, init_default_subscriber};
use axum::middleware::from_fn;
use health::health_router;
use custom_middleware::hello_world_middlware;
use rusty_lambda::{AppState, web::web_router};

fn init_router(app_state: Arc<AppState>) -> Router {
    Router::new()
        .merge(health_router())
        .merge(web_router())
        .layer(from_fn(hello_world_middlware))
        .with_state(app_state)
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    init_default_subscriber();
    let app_state = Arc::new(AppState {
        counter: AtomicI32::new(0),
        todos: Mutex::new(vec![]),
    });

    let router = init_router(app_state);

    event!(Level::INFO, "Starting server on port 9000");
    run(router).await?;

    Ok(())
}
