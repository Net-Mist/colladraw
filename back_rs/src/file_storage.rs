use crate::domain::{AppError, AppResult, UploadResult};
use axum::{
    body::Body,
    extract::{Multipart, Path},
    http::{header, StatusCode},
    response::Response,
    Json,
};
use std::path::PathBuf;
use tokio::{
    fs::{create_dir_all, File},
    io::{AsyncReadExt, AsyncWriteExt},
};
use tracing::info;
use uuid::Uuid;

const UPLOADS_DIR: &str = "uploads";

pub async fn setup_file_storage() -> AppResult<()> {
    create_dir_all(UPLOADS_DIR).await?;
    Ok(())
}

pub async fn save_file(filename: &str, content: &[u8]) -> AppResult<String> {
    let file_path = PathBuf::from(filename);
    let file_extension = file_path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("");
    let base_filename = file_path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("file");
    
    let unique_filename = if file_extension.is_empty() {
        format!("{}_{}", base_filename, Uuid::new_v4())
    } else {
        format!("{}_{}_{}.{}", base_filename, Uuid::new_v4(), "file", file_extension)
    };
    
    let file_path = PathBuf::from(UPLOADS_DIR).join(&unique_filename);
    
    let mut file = File::create(&file_path).await?;
    file.write_all(content).await?;
    
    info!("Saved file: {}", unique_filename);
    Ok(unique_filename)
}

pub async fn load_file(filename: &str) -> AppResult<Vec<u8>> {
    let file_path = PathBuf::from(UPLOADS_DIR).join(filename);
    
    if !file_path.exists() {
        return Err(AppError::FileNotFound(filename.to_string()));
    }
    
    let mut file = File::open(&file_path).await?;
    let mut contents = Vec::new();
    file.read_to_end(&mut contents).await?;
    
    Ok(contents)
}

pub async fn upload_file(mut multipart: Multipart) -> AppResult<Json<UploadResult>> {
    while let Some(field) = multipart.next_field().await.map_err(|e| {
        AppError::Internal(anyhow::anyhow!("Failed to process multipart field: {}", e))
    })? {
        if field.name() == Some("file") {
            let filename = field
                .file_name()
                .ok_or_else(|| AppError::Internal(anyhow::anyhow!("File must have a filename")))?
                .to_string();
            
            let content_type = field.content_type().unwrap_or("application/octet-stream");
            info!("Received file with content type: {}", content_type);
            info!("Received file with filename: {}", filename);
            
            let data = field.bytes().await.map_err(|e| {
                AppError::Internal(anyhow::anyhow!("Failed to read file data: {}", e))
            })?;
            
            let unique_filename = save_file(&filename, &data).await?;
            
            return Ok(Json(UploadResult {
                filename: unique_filename.clone(),
                url: format!("/files/{}", unique_filename),
            }));
        }
    }
    
    Err(AppError::Internal(anyhow::anyhow!("No file field found in multipart data")))
}

pub async fn serve_file(Path(filename): Path<String>) -> AppResult<Response> {
    let file_path = PathBuf::from(UPLOADS_DIR).join(&filename);
    
    if !file_path.exists() {
        return Err(AppError::FileNotFound(filename));
    }
    
    // Read the file content
    let content = load_file(&filename).await?;
    
    // Guess the content type from the file extension
    let content_type = mime_guess::from_path(&file_path)
        .first_or_octet_stream()
        .to_string();
    
    // Build response with appropriate content type
    let response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .body(Body::from(content))
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to build response: {}", e)))?;
    
    Ok(response)
}
