use axum::Router;
use axum::extract::FromRef;
use back_rs::domain::{ColladrawType, ServingModel};
use back_rs::infra::axum::build_app;
use back_rs::infra::axum::client_state_sync::{ClientStateSyncRoute, ClientsState};
use back_rs::infra::axum::cors::AddCors;
use back_rs::infra::axum::file_storage::FileStorageRoutes;
use back_rs::infra::axum::health_check::HealthCheckRoutes;
use back_rs::infra::axum::model_runner::{ModelRunnerRoutes, RunnerState};
use back_rs::infra::axum::proxy::{ProxyRoute, ProxyState};
use back_rs::infra::axum::user::{UserRoutes, UserState};
use back_rs::infra::sqlx::{create_connection_pool, create_tables, set_all_user_disconnected};
use back_rs::services::runner_manager::RunnerManager;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::vec;
use tokio::sync::{RwLock, broadcast};
use tower_http::trace::TraceLayer;
use tracing::{Level, info};

use anyhow::Result;

#[derive(Clone)]
pub struct AppState {
    // for the file_storage service
    pub upload_dir: PathBuf,

    // for the client state sync
    pub tx: Arc<RwLock<HashMap<i64, broadcast::Sender<String>>>>,

    // mutable state of the runners
    pub runner_manager: RunnerManager,

    pub db_connection_pool: sqlx::Pool<sqlx::Sqlite>,

    // model directly served by the backend
    pub models: Vec<ServingModel>,
    pub is_busy: Arc<RwLock<bool>>,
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

impl FromRef<AppState> for ClientsState {
    fn from_ref(app_state: &AppState) -> ClientsState {
        ClientsState {
            tx: app_state.tx.clone(),
            db_connection_pool: app_state.db_connection_pool.clone(),
        }
    }
}

impl FromRef<AppState> for UserState {
    fn from_ref(app_state: &AppState) -> UserState {
        UserState {
            db_connection_pool: app_state.db_connection_pool.clone(),
        }
    }
}

impl FromRef<AppState> for RunnerState {
    fn from_ref(app_state: &AppState) -> RunnerState {
        RunnerState {
            models: app_state.models.clone(),
            is_busy: app_state.is_busy.clone(),
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(Level::DEBUG)
        .init();
    info!("Starting Colladraw Rust Backend");

    info!("Initializing DB");
    let pool = create_connection_pool(&PathBuf::from("db.sqlite")).await?;
    create_tables(&pool).await?;
    set_all_user_disconnected(&pool).await?;

    let app_state = AppState {
        upload_dir: PathBuf::from("uploads"),
        tx: Arc::new(RwLock::new(HashMap::new())),
        runner_manager: RunnerManager::new(vec![
            // "http://seb_us.animaj.local:8000".to_string(),
            "http://localhost:8001".to_string(),
        ]),
        db_connection_pool: pool,
        models: vec![ServingModel {
            name: "fake_kontext".to_string(),
            inputs: HashMap::from([
                ("input_image".to_string(), ColladrawType::Image),
                ("input_text".to_string(), ColladrawType::Text),
            ]),
            output_type: ColladrawType::Image,
        }],
        is_busy: Arc::new(RwLock::new(false)),
    };

    // Start the health checker
    info!("Starting runner health checker");
    app_state.runner_manager.start_health_checker().await;

    let router = Router::new()
        .health_check_route()
        .client_state_sync_route()
        .file_storage_routes(&app_state.upload_dir)?
        .proxy_route()
        .user_routes()
        .fake_kontext_model_route()
        .list_models_route()
        .busy_route()
        .layer(TraceLayer::new_for_http())
        .add_cors_any_origin()
        .with_state(app_state);

    let service = build_app(router, "0.0.0.0:8001").await?;
    service.await.expect("Failed to start server");
    Ok(())
}
