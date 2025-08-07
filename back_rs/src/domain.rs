use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ColladrawType {
    Image,
    RgbImage,
    RgbaImage,
    GrayscaleImage,
    Text,
    Audio,
    Video,
    BinaryMaskImage,
    DepthMap,
    Integer,
    Real,
    Mesh,
    TexturedMesh,
    RgbImageList,
    RgbaImageList,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServingModel {
    pub name: String,
    pub inputs: HashMap<String, ColladrawType>,
    pub output_type: ColladrawType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunnerStatus {
    pub url: String,
    pub healthy: bool,
    pub models: Vec<ServingModel>,
}

impl RunnerStatus {
    pub fn new(url: String) -> Self {
        Self {
            url,
            healthy: false,
            models: Vec::new(),
        }
    }

    pub fn serve_model(&self, model_name: &str) -> bool {
        self.models.iter().any(|model| model.name == model_name)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UploadResult {
    pub filename: String,
    pub url: String,
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("File not found: {0}")]
    FileNotFound(String),

    #[error("No healthy runner available for model: {0}")]
    NoHealthyRunner(String),

    #[error("Runner request failed: {0}")]
    RunnerRequestFailed(String),

    #[error("Unsupported content type: {0}")]
    UnsupportedContentType(String),

    #[error("Internal error: {0}")]
    Internal(#[from] anyhow::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
}

impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        use axum::Json;
        use axum::http::StatusCode;

        let (status, error_message) = match self {
            AppError::FileNotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            AppError::NoHealthyRunner(_) => (StatusCode::SERVICE_UNAVAILABLE, self.to_string()),
            AppError::RunnerRequestFailed(_) => (StatusCode::BAD_GATEWAY, self.to_string()),
            AppError::UnsupportedContentType(_) => (StatusCode::BAD_REQUEST, self.to_string()),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()),
        };

        (
            status,
            Json(serde_json::json!({
                "error": error_message
            })),
        )
            .into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;
