mod domain;
mod file_storage;
mod proxy;
mod runner_manager;
mod websocket;

use crate::domain::{AppResult, RunnerStatus};
use crate::file_storage::{serve_file, setup_file_storage, upload_file};
use crate::proxy::proxy_to_runner;
use crate::runner_manager::RunnerManager;
use crate::websocket::{websocket_handler, WebSocketState};
use axum::{
    extract::State,
    http::Method,
    response::Json,
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::cors::{Any, CorsLayer};
use tracing::{info, Level};
use tracing_subscriber;

#[tokio::main]
async fn main() -> AppResult<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    info!("Starting Colladraw Rust Backend");

    // Setup file storage
    setup_file_storage().await?;

    // Initialize runner manager with predefined runners
    let runners = vec![
        "http://seb_us.animaj.local:8000".to_string(),
        // "http://localhost:8000".to_string(),
    ];
    
    let runner_manager = Arc::new(RunnerManager::new(runners));

    // Start the health checker
    info!("Starting runner health checker");
    runner_manager.start_health_checker().await;

    // Initialize WebSocket state
    let ws_state = WebSocketState::new();

    // Build the application router
    let app = Router::new()
        // File storage endpoints
        .route("/upload", post(upload_file))
        .route("/files/:filename", get(serve_file))
        // Proxy endpoint
        .route("/infer/:path", post(proxy_to_runner))
        // Runner info endpoint
        .route("/runners/info", get(runners_info))
        // Health endpoint
        .route("/health", get(health_check))
        // Shared state for proxy endpoints
        .with_state(runner_manager)
        // WebSocket endpoint for state synchronization (separate router with its own state)
        .merge(
            Router::new()
                .route("/ws", get(websocket_handler))
                .with_state(ws_state)
        )
        // CORS layer
        .layer(
            ServiceBuilder::new().layer(
                CorsLayer::new()
                    .allow_origin(Any)
                    .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
                    .allow_headers(Any),
            ),
        );

    // Start the server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8001")
        .await
        .expect("Failed to bind to address");
    
    info!("Server listening on http://0.0.0.0:8001");
    
    axum::serve(listener, app)
        .await
        .expect("Failed to start server");

    Ok(())
}

async fn runners_info(
    State(runner_manager): State<Arc<RunnerManager>>,
) -> Json<Vec<RunnerStatus>> {
    Json(runner_manager.get_runners().await)
}

async fn health_check() -> Json<bool> {
    Json(true)
}
