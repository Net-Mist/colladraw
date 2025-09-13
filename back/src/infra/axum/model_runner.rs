use std::sync::Arc;

use anyhow::anyhow;
use axum::{
    Router,
    body::Body,
    extract::{FromRef, Multipart, State},
    http::{StatusCode, header},
    response::Response,
    routing::{get, post},
};
use tokio::sync::RwLock;
use tracing::info;

use crate::{domain::ServingModel, infra::axum::AppError};

#[derive(Clone)]
pub struct RunnerState {
    pub models: Vec<ServingModel>,
    pub is_busy: Arc<RwLock<bool>>,
}

pub trait ModelRunnerRoutes: Sized {
    fn list_models_route(self) -> Self;
    fn fake_kontext_model_route(self) -> Self;
    fn busy_route(self) -> Self;
}

impl<S> ModelRunnerRoutes for Router<S>
where
    S: Clone + Send + Sync + 'static,
    RunnerState: FromRef<S>,
{
    fn list_models_route(self) -> Self {
        self.route("/models", get(list_models))
    }

    fn fake_kontext_model_route(self) -> Self {
        self.route("/infer/fake_kontext", post(serve_fake_kontext_model))
    }

    fn busy_route(self) -> Self {
        self.route("/busy", get(is_busy))
    }
}

pub async fn is_busy(State(state): axum::extract::State<RunnerState>) -> axum::Json<bool> {
    axum::Json(*state.is_busy.read().await)
}

#[axum::debug_handler]
pub async fn serve_fake_kontext_model(
    State(state): axum::extract::State<RunnerState>,
    mut multipart: Multipart,
) -> Result<Response, AppError> {
    let mut busy_guard = state.is_busy.write().await;
    if *busy_guard {
        return Err(AppError(anyhow!(
            "Server is busy running another model".to_string()
        )));
    }
    *busy_guard = true;
    drop(busy_guard);

    let mut image = None;
    let mut text = None;

    while let Some(field) = multipart.next_field().await.unwrap() {
        match field.name() {
            Some("input_image") => {
                image = Some(field.bytes().await.unwrap());
            }
            Some("input_text") => {
                text = Some(field.text().await.unwrap());
            }
            _ => continue,
        }
    }
    info!("Prompt is {text:?}");
    if image.is_none() {
        return Err(AppError(anyhow!("Image field is required".to_string())));
    }
    if text.is_none() {
        return Err(AppError(anyhow!("Text field is required".to_string())));
    }

    // if prompt is a int, then wait for this duration
    if let Ok(duration) = text.unwrap().parse::<u64>() {
        tokio::time::sleep(tokio::time::Duration::from_secs(duration)).await;
    }

    let mut busy_guard = state.is_busy.write().await;
    *busy_guard = false;

    // Build response with appropriate content type
    let response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "image/png")
        .body(Body::from(image.unwrap()))?;
    Ok(response)
}

pub async fn list_models(
    State(state): axum::extract::State<RunnerState>,
) -> axum::Json<Vec<ServingModel>> {
    axum::Json(state.models.clone())
}

#[cfg(test)]
pub mod tests {
    use std::collections::HashMap;

    use bytes::Bytes;
    use reqwest::multipart;

    use crate::{
        domain::ColladrawType::{Image, Text},
        infra::axum::run_app_random_local_addr,
    };

    use super::*;

    pub fn get_state() -> RunnerState {
        let model_input = HashMap::from([
            ("input_image".to_string(), Image),
            ("input_text".to_string(), Text),
        ]);
        RunnerState {
            models: vec![ServingModel {
                name: "fake_kontext".to_string(),
                inputs: model_input,
                output_type: Image,
            }],
            is_busy: Arc::new(RwLock::new(false)),
        }
    }

    pub fn get_random_image_part() -> multipart::Part {
        multipart::Part::text("random image")
            .file_name("random.png")
            .mime_str("image/png")
            .expect("Failed to create multipart part")
    }

    #[tokio::test]
    async fn test_list_models_route() {
        let state = get_state();
        let router = Router::new()
            .fake_kontext_model_route()
            .list_models_route()
            .with_state(state);

        let port = run_app_random_local_addr(router).await.unwrap();
        let client = reqwest::Client::new();
        let response = client
            .get(format!("http://127.0.0.1:{port}/models"))
            .send()
            .await
            .expect("Failed to execute the request");
        println!("{response:?}");
        assert!(response.status().is_success());
        let body = response
            .json::<Vec<ServingModel>>()
            .await
            .expect("Failed to parse response");
        assert_eq!(body.len(), 1);
        assert_eq!(body[0].name, "fake_kontext");
        assert_eq!(body[0].inputs.len(), 2);
        assert!(body[0].inputs.contains_key("input_image"));
        assert!(body[0].inputs.contains_key("input_text"));
        assert_eq!(body[0].output_type, Image);
    }

    #[tokio::test]
    async fn test_serve_fake_kontext_model() {
        let state = get_state();
        let router = Router::new().fake_kontext_model_route().with_state(state);
        let port = run_app_random_local_addr(router).await.unwrap();
        let client = reqwest::Client::new();
        let test_file_part = get_random_image_part();
        let form = reqwest::multipart::Form::new()
            .text("input_text", "This is a test prompt")
            .part("input_image", test_file_part);
        let response = client
            .post(format!("http://127.0.0.1:{port}/infer/fake_kontext"))
            .multipart(form)
            .send()
            .await
            .expect("Failed to execute the request");
        println!("{response:?}");
        assert!(response.status().is_success());
        let bytes = response
            .bytes()
            .await
            .expect("Failed to read response body");
        assert!(!bytes.is_empty(), "Response body should not be empty");
        assert_eq!(bytes, Bytes::from("random image"));
    }

    #[tokio::test]
    async fn test_serve_fake_kontext_model_missing_image() {
        let state = get_state();
        let router = Router::new().fake_kontext_model_route().with_state(state);
        let port = run_app_random_local_addr(router).await.unwrap();
        let client = reqwest::Client::new();
        let form = reqwest::multipart::Form::new().text("input_text", "This is a test prompt");
        let response = client
            .post(format!("http://127.0.0.1:{port}/infer/fake_kontext"))
            .multipart(form)
            .send()
            .await
            .expect("Failed to execute the request");
        println!("{response:?}");
        assert!(response.status().is_server_error());
        let bytes = response
            .bytes()
            .await
            .expect("Failed to read response body");
        assert!(!bytes.is_empty(), "Response body should not be empty");
        assert_eq!(
            bytes,
            Bytes::from("Something went wrong: Image field is required")
        );
    }

    #[tokio::test]
    async fn test_multiple_call() {
        let state = get_state();
        let router = Router::new()
            .fake_kontext_model_route()
            .busy_route()
            .with_state(state);
        let port = run_app_random_local_addr(router).await.unwrap();
        let client = reqwest::Client::new();
        let form1 = reqwest::multipart::Form::new()
            .text("input_text", "1")
            .part("input_image", get_random_image_part());
        let form2 = reqwest::multipart::Form::new()
            .text("input_text", "3")
            .part("input_image", get_random_image_part());

        let req1 = async {
            // check the busy endpoint
            let busy_response = client
                .get(format!("http://127.0.0.1:{port}/busy"))
                .send()
                .await
                .expect("Failed to execute the busy endpoint request");

            let response = client
                .post(format!("http://127.0.0.1:{port}/infer/fake_kontext"))
                .multipart(form1)
                .send()
                .await
                .expect("Failed to execute the first request");

            (response, busy_response)
        };
        let req2 = async {
            // Wait 100 milliseconds before sending the second request
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

            // check the busy endpoint
            let busy_response = client
                .get(format!("http://127.0.0.1:{port}/busy"))
                .send()
                .await
                .expect("Failed to execute the busy endpoint request");

            let response = client
                .post(format!("http://127.0.0.1:{port}/infer/fake_kontext"))
                .multipart(form2)
                .send()
                .await
                .expect("Failed to execute the second request");

            (response, busy_response)
        };
        let ((response1, busy_response1), (response2, busy_response2)) = tokio::join!(req1, req2);

        // first request should have succeeded
        assert!(response1.status().is_success());
        let bytes = response1
            .bytes()
            .await
            .expect("Failed to read response body");
        assert!(!bytes.is_empty(), "Response body should not be empty");
        assert_eq!(bytes, Bytes::from("random image"));

        // Second request should fail because the server is busy
        assert!(response2.status().is_server_error());
        let bytes2 = response2
            .bytes()
            .await
            .expect("Failed to read response body");
        assert_eq!(
            bytes2,
            Bytes::from("Something went wrong: Server is busy running another model")
        );

        assert!(busy_response1.status().is_success());
        let busy_bytes = busy_response1
            .bytes()
            .await
            .expect("Failed to read busy response body");
        assert_eq!(busy_bytes, Bytes::from("false"));

        assert!(busy_response2.status().is_success());
        let busy_bytes = busy_response2
            .bytes()
            .await
            .expect("Failed to read busy response body");
        assert_eq!(busy_bytes, Bytes::from("true"));

        // check the busy endpoint again
        let busy_response = client
            .get(format!("http://127.0.0.1:{port}/busy"))
            .send()
            .await
            .expect("Failed to execute the busy endpoint request");
        assert!(busy_response.status().is_success());
        let busy_bytes = busy_response
            .bytes()
            .await
            .expect("Failed to read busy response body");
        assert_eq!(busy_bytes, Bytes::from("false"));
    }
}
