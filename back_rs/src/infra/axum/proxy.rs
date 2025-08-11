use crate::infra::axum::AppError;
use crate::services::file_storage::{load_file, save_file};
use crate::services::runner_manager::RunnerManager;
use anyhow::{Context, anyhow};
use axum::extract::FromRef;
use axum::{
    Router,
    extract::{Multipart, Path, State},
    routing::post,
};
use reqwest::Client;
use reqwest::multipart::Form;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;
use tracing::info;

#[derive(Debug, Clone)]
pub struct ProxyState {
    pub upload_path: PathBuf,
    pub runner_manager: RunnerManager,
}

impl FromRef<ProxyState> for PathBuf {
    fn from_ref(app_state: &ProxyState) -> PathBuf {
        app_state.upload_path.clone()
    }
}

pub trait ProxyRoute: Sized {
    fn proxy_route(self) -> Self;
}

impl<S> ProxyRoute for Router<S>
where
    S: Clone + Send + Sync + 'static,
    ProxyState: FromRef<S>,
{
    fn proxy_route(self) -> Self {
        self.route("/infer/{model_name}", post(proxy_infer))
    }
}

#[axum::debug_handler]
pub async fn proxy_infer(
    State(state): State<ProxyState>,
    Path(model_name): Path<String>,
    mut multipart: Multipart,
) -> Result<String, AppError> {
    // Find a healthy runner
    let runner_url = state
        .runner_manager
        .find_healthy_runner_for_model(&model_name)
        .await;
    // Todo: check if runners are busy
    let runner_url = runner_url
        .first()
        .context(format!("Can't find healthy runner for {model_name}"))?;

    // Process multipart form data
    // replace every path to the file storage service by actual file data
    let mut form_data: HashMap<String, String> = HashMap::new();
    let mut file_parts: Vec<(String, Vec<u8>, String)> = Vec::new();

    while let Some(field) = multipart
        .next_field()
        .await
        .context("Failed to process multipart field".to_string())?
    {
        // all fields must have a name
        if field.name().is_none() {
            return Err(AppError(anyhow!("Multipart field must have a name")));
        }
        let field_name = field.name().unwrap().to_string();

        // Files shouldn't be sent directly, they should be referenced by URL
        if field.file_name().is_some() {
            return Err(AppError(anyhow!(
                "Files should be referenced by URL, not sent directly"
            )));
        }

        let value = field
            .text()
            .await
            .context(format!("Failed to read text field: {field_name}"))?;

        // Check if this is a file reference (URL pointing to our file storage)
        if value.starts_with("http") && value.contains("/files/") {
            // Extract filename and load file content
            let filename = value
                .split("/files/")
                .nth(1)
                .context(format!("Failed to extract filename from: {value}"))?;

            info!("Fetching file from storage: {filename} for field: {field_name}");
            let file_content = load_file(filename, &state.upload_path).await?;

            // Guess content type from filename
            // TODO not sure if this is useful
            let content_type = mime_guess::from_path(filename)
                .first_or_octet_stream()
                .to_string();

            file_parts.push((field_name, file_content, content_type));
        } else {
            form_data.insert(field_name, value);
        }
    }

    // Create HTTP client with longer timeout for model inference
    let client = Client::builder()
        .timeout(Duration::from_secs(600))
        .build()
        .context("Failed to create HTTP client")?;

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
            .map_err(|e| AppError(anyhow::anyhow!("Invalid content type: {}", e)))?;
        form = form.part(field_name, part);
    }

    // Forward request to runner
    let url = format!("{runner_url}/infer/{model_name}");
    info!("Forwarding request to runner {runner_url} for model {model_name}");

    let response = client
        .post(&url)
        .multipart(form)
        .send()
        .await
        .context(format!("Failed to send request to runner at {url}"))?;

    if !response.status().is_success() {
        return Err(AppError(anyhow!(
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
        let filename_stem = format!("result_{}", model_name.replace('/', "_"));
        let filename_suffix = if content_type.starts_with("image/png") {
            "result.png"
        } else {
            "result.jpg"
        };
        let filename = format!("{filename_stem}.{filename_suffix}");

        let content = response
            .bytes()
            .await
            .context("Failed to read response content".to_string())?;

        let unique_filename = save_file(&filename, &content, &state.upload_path).await?;
        Ok(format!("/files/{unique_filename}"))
    } else {
        Err(AppError(anyhow!(
            "Unsupported content type: {}. Expected image/png or image/jpeg",
            content_type
        )))
    }
}

#[cfg(test)]
mod tests {
    use reqwest::multipart;

    use super::*;
    use crate::infra::axum::{
        file_storage::{FileStorageRoutes, tests::create_tmp_dir},
        health_check::HealthCheckRoutes,
        model_runner::{
            ModelRunnerRoutes,
            tests::{get_random_image_part, get_state as get_runner_state},
        },
        run_app_random_local_addr,
    };

    // Basic case: a fake kontext model is running, and registered in the runner manager
    // The proxy can redirect the request to the runner
    #[tokio::test]
    async fn test_proxy_infer() {
        // Start a fake model runner
        let state = get_runner_state();
        let router = Router::new()
            .fake_kontext_model_route()
            .list_models_route()
            .health_check_route()
            .with_state(state);
        let runner_port = run_app_random_local_addr(router).await.unwrap();

        // Start the proxy server
        let upload_dir = create_tmp_dir();
        let state = ProxyState {
            upload_path: upload_dir.clone(),
            runner_manager: RunnerManager::new(vec![format!("http://localhost:{runner_port}")]),
        };
        state.runner_manager.start_health_checker().await;
        let router = Router::new()
            .proxy_route()
            .file_storage_routes(&upload_dir)
            .unwrap()
            .with_state(state);
        let proxy_port = run_app_random_local_addr(router).await.unwrap();

        // Upload a test image to the file storage
        let client = reqwest::Client::new();
        let test_file_part = get_random_image_part();
        let form = multipart::Form::new().part("file", test_file_part);
        let response = client
            .post(format!("http://127.0.0.1:{proxy_port}/upload"))
            .multipart(form)
            .send()
            .await
            .expect("Failed to execute the request");
        assert!(response.status().is_success());
        let file_name = response.text().await.expect("Failed to read response text");

        // wait a little bit
        tokio::time::sleep(Duration::from_millis(100)).await;

        // Call the proxy with the uploaded file
        let form = multipart::Form::new()
            .text("input_text", "This is a test prompt")
            .text(
                "input_image",
                format!("http://127.0.0.1:{proxy_port}/files/{file_name}"),
            );
        let response = client
            .post(format!("http://127.0.0.1:{proxy_port}/infer/fake_kontext"))
            .multipart(form)
            .send()
            .await
            .expect("Failed to execute the request");
        println!("{:?}", &response);
        assert!(response.status().is_success());
        let result_url = response.text().await.expect("Failed to read response text");
        assert!(result_url.starts_with("/files/"));
    }
}
