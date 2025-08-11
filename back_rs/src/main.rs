use axum::extract::FromRef;
use axum::Router;
use back_rs::infra::axum::build_app;
use back_rs::infra::axum::file_storage::FileStorageRoutes;
use back_rs::infra::axum::health_check::HealthCheckRoutes;
use back_rs::infra::axum::proxy::{ProxyRoute, ProxyState};
use back_rs::services::runner_manager::RunnerManager;
use std::path::PathBuf;
use tracing::{Level, info};

use anyhow::Result;

#[derive(Clone)]
pub struct AppState {
    // for the file_storage service
    pub upload_dir: PathBuf,

    // mutable state of the runners
    pub runner_manager: RunnerManager,
}

impl FromRef<AppState> for PathBuf {
    fn from_ref(app_state: &AppState) -> PathBuf {
        app_state.upload_dir.clone()
    }
}

impl FromRef<AppState> for ProxyState {
    fn from_ref(app_state: &AppState) -> ProxyState {
        ProxyState {
            upload_path: app_state.upload_dir.clone(),
            runner_manager: app_state.runner_manager.clone(),
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();
    info!("Starting Colladraw Rust Backend");

    let app_state = AppState {
        upload_dir: PathBuf::from("uploads"),
        runner_manager: RunnerManager::new(vec![
            "http://seb_us.animaj.local:8000".to_string(),
            // "http://localhost:8000".to_string(),
        ]),
    };

    // Start the health checker
    info!("Starting runner health checker");
    app_state.runner_manager.start_health_checker().await;

    let router = Router::new()
        .health_check_route()
        .file_storage_routes(&app_state.upload_dir)?
        .proxy_route()
        .with_state(app_state);

    // Initialize WebSocket state
    // let ws_state = WebSocketState::new();

    // // Build the application router
    //     // WebSocket endpoint for state synchronization (separate router with its own state)
    //     .merge(
    //         Router::new()
    //             .route("/ws", get(websocket_handler))
    //             .with_state(ws_state),
    //     )
    //     // CORS layer
    //     .layer(
    //         ServiceBuilder::new().layer(
    //             CorsLayer::new()
    //                 .allow_origin(Any)
    //                 .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
    //                 .allow_headers(Any),
    //         ),
    //     );

    let service = build_app(router, "0.0.0.0:8001").await?;
    service.await.expect("Failed to start server");
    Ok(())
}
