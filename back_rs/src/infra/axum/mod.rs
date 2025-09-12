pub mod client_state_sync;
pub mod cors;
pub mod file_storage;
pub mod health_check;
pub mod model_runner;
pub mod proxy;
pub mod user;

use anyhow::{Context, Result};
use axum::{
    Router,
    http::StatusCode,
    response::{IntoResponse, Response},
    serve::Serve,
};
use tracing::info;

pub async fn build_app(
    router: Router,
    addr: &str,
) -> Result<Serve<tokio::net::TcpListener, Router, Router>> {
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .context(format!("Failed to bind to address {addr}"))?;
    info!("Server listening on {addr}");
    Ok(axum::serve(listener, router))
}

pub async fn run_app_random_local_addr(router: Router) -> Result<u16> {
    let service = build_app(router, "127.0.0.1:0").await?;
    let port = service.local_addr()?.port();
    println!("Server running on port {port}");

    tokio::spawn(async move {
        service.await.expect("Failed to start the server");
    });
    Ok(port)
}

pub struct AppError(anyhow::Error);

// Tell axum how to convert `AppError` into a response.
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Something went wrong: {}", self.0),
        )
            .into_response()
    }
}

// This enables using `?` on functions that return `Result<_, anyhow::Error>` to turn them into
// `Result<_, AppError>`. That way you don't need to do that manually.
impl<E> From<E> for AppError
where
    E: Into<anyhow::Error>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}
