use crate::infra::axum::AppError;
use crate::services::file_storage::{load_file, save_file};
use anyhow::Context;
use axum::extract::FromRef;
use axum::{
    Router,
    body::Body,
    extract::{Multipart, State},
    http::{StatusCode, header},
    response::Response,
    routing::{get, post},
};
use std::path::{Path, PathBuf};
use tracing::info;

pub trait FileStorageRoutes: Sized {
    fn file_storage_routes(self, upload_dir: &Path) -> anyhow::Result<Self>;
}

impl<S> FileStorageRoutes for Router<S>
where
    S: Clone + Send + Sync + 'static,
    PathBuf: FromRef<S>,
{
    fn file_storage_routes(self, upload_dir: &Path) -> anyhow::Result<Self> {
        std::fs::create_dir_all(upload_dir).context("Failed to create upload directory")?;

        let router = self
            .route("/upload", post(upload_file))
            .route("/files/{filename}", get(serve_file));
        Ok(router)
    }
}

#[axum::debug_handler]
pub async fn upload_file(
    State(upload_dir): State<PathBuf>,
    mut multipart: Multipart,
) -> Result<String, AppError> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError(anyhow::anyhow!("Failed to process multipart field: {}", e)))?
    {
        if field.name() == Some("file") {
            let filename = field
                .file_name()
                .ok_or_else(|| AppError(anyhow::anyhow!("File must have a filename")))?
                .to_string();

            let content_type = field.content_type().unwrap_or("application/octet-stream");
            info!("Received file with content type: {}", content_type);
            info!("Received file with filename: {}", filename);

            let data = field
                .bytes()
                .await
                .map_err(|e| AppError(anyhow::anyhow!("Failed to read file data: {}", e)))?;

            let unique_filename = save_file(&filename, &data, &upload_dir).await?;

            return Ok(unique_filename);
        }
    }

    Err(AppError(anyhow::anyhow!(
        "No file field found in multipart data"
    )))
}

pub async fn serve_file(
    axum::extract::Path(filename): axum::extract::Path<String>,
    State(upload_dir): State<PathBuf>,
) -> Result<Response, AppError> {
    let file_path = upload_dir.join(&filename);

    // Read the file content
    let content = load_file(&filename, &upload_dir).await?;

    // Guess the content type from the file extension
    let content_type = mime_guess::from_path(&file_path)
        .first_or_octet_stream()
        .to_string();

    // Build response with appropriate content type
    let response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .body(Body::from(content))
        .map_err(|e| AppError(anyhow::anyhow!("Failed to build response: {}", e)))?;

    Ok(response)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::infra::axum::run_app_random_local_addr;
    use axum::Router;
    use bytes::Bytes;
    use reqwest::multipart;
    use std::env;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    pub fn create_tmp_dir() -> PathBuf {
        let tmp_dir = env::temp_dir();
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        tmp_dir.join(format!("test_upload_{unique}"))
    }

    #[tokio::test]
    async fn test_file_storage() {
        // Create a temporary folder
        let upload_dir = create_tmp_dir();
        fs::create_dir(&upload_dir).expect("Failed to create temporary directory");

        let router = Router::new()
            .file_storage_routes(&upload_dir)
            .expect("Failed to create file storage routes")
            .with_state(upload_dir.clone());

        let port = run_app_random_local_addr(router).await.unwrap();
        let client = reqwest::Client::new();

        // see https://docs.rs/reqwest/0.11.27/reqwest/blocking/multipart/index.html
        // for how to upload files with reqwest
        let test_file_part = multipart::Part::text("random stuff")
            .file_name("random.txt")
            .mime_str("text/plain")
            .expect("Failed to create multipart part");
        let form = multipart::Form::new().part("file", test_file_part);

        let response = client
            .post(format!("http://127.0.0.1:{port}/upload"))
            .multipart(form)
            .send()
            .await
            .expect("Failed to execute the request");

        println!("{response:?}");
        assert!(response.status().is_success());
        assert_eq!(response.content_length(), Some(47));
        let file_name = response.text().await.expect("Failed to read response text");
        assert!(file_name.starts_with("random_"));
        assert!(file_name.ends_with(".txt"));

        // check that the file was saved
        let saved_file_path = upload_dir.join(&file_name);
        assert!(
            saved_file_path.exists(),
            "File was not saved to the upload directory"
        );

        // check that we can get back the file using the API
        let response = client
            .get(format!("http://127.0.0.1:{port}/files/{file_name}"))
            .send()
            .await
            .expect("Failed to execute the request");

        assert!(response.status().is_success());
        assert_eq!(response.content_length(), Some(12));
        let file_content = response
            .bytes()
            .await
            .expect("Failed to read response bytes");
        assert_eq!(file_content, Bytes::from("random stuff"));

        // Clean up the temporary directory
        fs::remove_dir_all(upload_dir).expect("Failed to remove temporary directory");
    }
}
