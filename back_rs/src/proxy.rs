use crate::domain::{AppError, AppResult};

use crate::services::file_storage::{load_file, save_file};
use crate::services::runner_manager::RunnerManager;
use axum::extract::{Multipart, Path, State};
use reqwest::{Client, multipart::Form};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tracing::info;

pub async fn proxy_to_runner(
    State(runner_manager): State<Arc<RunnerManager>>,
    Path(path): Path<String>,
    mut multipart: Multipart,
) -> AppResult<String> {
    // Find a healthy runner
    let runner_url = runner_manager.find_healthy_runner_for_model(&path).await;
    let runner_url = runner_url.first()
        .ok_or_else(|| AppError::NoHealthyRunner(path.clone()))?;

    // Process multipart form data
    let mut form_data: HashMap<String, String> = HashMap::new();
    let mut file_parts: Vec<(String, Vec<u8>, String)> = Vec::new();

    while let Some(field) = multipart.next_field().await.map_err(|e| {
        AppError::Internal(anyhow::anyhow!("Failed to process multipart field: {}", e))
    })? {
        if let Some(field_name) = field.name() {
            let field_name = field_name.to_string();

            if let Some(_filename) = field.file_name() {
                // This is a file field
                let content_type = field
                    .content_type()
                    .unwrap_or("application/octet-stream")
                    .to_string();
                let data = field.bytes().await.map_err(|e| {
                    AppError::Internal(anyhow::anyhow!("Failed to read file data: {}", e))
                })?;

                file_parts.push((field_name, data.to_vec(), content_type));
            } else {
                // This is a text field
                let value = field.text().await.map_err(|e| {
                    AppError::Internal(anyhow::anyhow!("Failed to read text field: {}", e))
                })?;

                // Check if this is a file reference (URL pointing to our file storage)
                if value.starts_with("http") && value.contains("/files/") {
                    // Extract filename and load file content
                    let filename = value.split("/files/").nth(1).ok_or_else(|| {
                        AppError::Internal(anyhow::anyhow!("Invalid file URL format: {}", value))
                    })?;

                    info!(
                        "Fetching file from storage: {} for field: {}",
                        filename, field_name
                    );
                    let file_content = load_file(filename, &PathBuf::from("UPLOADS_DIR")).await?;

                    // Guess content type from filename
                    let content_type = mime_guess::from_path(filename)
                        .first_or_octet_stream()
                        .to_string();

                    file_parts.push((field_name, file_content, content_type));
                } else {
                    form_data.insert(field_name, value);
                }
            }
        }
    }

    // Create HTTP client with longer timeout for model inference
    let client = Client::builder()
        .timeout(Duration::from_secs(600))
        .build()
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to create HTTP client: {}", e)))?;

    // Build the form for the runner request
    let mut form = Form::new();

    // Add text fields
    for (key, value) in form_data {
        form = form.text(key, value);
    }

    // Add file fields
    for (field_name, content, content_type) in file_parts {
        let part = reqwest::multipart::Part::bytes(content)
            .mime_str(&content_type)
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Invalid content type: {}", e)))?;
        form = form.part(field_name, part);
    }

    // Forward request to runner
    let url = format!("{runner_url}/infer/{path}");
    info!(
        "Forwarding request to runner {} for model {}",
        runner_url, path
    );

    let response = client
        .post(&url)
        .multipart(form)
        .send()
        .await
        .map_err(|e| AppError::RunnerRequestFailed(e.to_string()))?;

    if !response.status().is_success() {
        return Err(AppError::RunnerRequestFailed(format!(
            "Runner returned status: {}",
            response.status()
        )));
    }

    // Check response content type
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|ct| ct.to_str().ok())
        .unwrap_or("")
        .to_lowercase();

    if content_type.starts_with("image/png") || content_type.starts_with("image/jpeg") {
        // Save the file using the file storage service
        let filename_stem = format!("result_{}", path.replace('/', "_"));
        let filename_suffix = if content_type.starts_with("image/png") {
            "result.png"
        } else {
            "result.jpg"
        };
        let filename = format!("{filename_stem}.{filename_suffix}");

        let content = response.bytes().await.map_err(|e| {
            AppError::RunnerRequestFailed(format!("Failed to read response content: {e}"))
        })?;

        let unique_filename = save_file(&filename, &content, &PathBuf::from("UPLOADS_DIR")).await?;
        Ok(format!("/files/{unique_filename}"))
    } else {
        Err(AppError::UnsupportedContentType(format!(
            "Expected image/png or image/jpeg, got: {content_type}"
        )))
    }
}
