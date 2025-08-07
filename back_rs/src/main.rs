use axum::{Router, extract::State, http::Method, response::Json, routing::get};
use back_rs::domain::{AppResult, RunnerStatus};
use back_rs::infra::axum::build_app;
use back_rs::infra::axum::file_storage::FileStorageRoutes;
use back_rs::infra::axum::health_check::HealthCheckRoutes;
use back_rs::services::runner_manager::RunnerManager;
use back_rs::state;
use back_rs::websocket::{WebSocketState, websocket_handler};
use std::path::PathBuf;
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::cors::{Any, CorsLayer};
use tracing::{Level, info};

#[tokio::main]
async fn main() -> AppResult<()> {
    // Initialize tracing
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    info!("Starting Colladraw Rust Backend");

    // Setup file storage
    // setup_file_storage().await?;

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
        .health_check_route()
        .file_storage_routes(&PathBuf::from("uploads"))?
        // .route("/upload", post(upload_file))
        // .route("/files/:filename", get(serve_file))
        // // Proxy endpoint
        // .route("/infer/:path", post(proxy_to_runner))
        // // Runner info endpoint
        // .route("/runners/info", get(runners_info))
        // Health endpoint
        // Shared state for proxy endpoints
        // .with_state(runner_manager)
        // WebSocket endpoint for state synchronization (separate router with its own state)
        .merge(
            Router::new()
                .route("/ws", get(websocket_handler))
                .with_state(ws_state),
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

    let app = app.with_state(state::AppState {
        upload_dir: PathBuf::from("uploads"),
    });

    // Start the server
    let service = build_app(app, "0.0.0.0:8001").await?;

    service.await.expect("Failed to start server");

    Ok(())
}

async fn runners_info(State(runner_manager): State<Arc<RunnerManager>>) -> Json<Vec<RunnerStatus>> {
    Json(runner_manager.get_runners().await)
}
