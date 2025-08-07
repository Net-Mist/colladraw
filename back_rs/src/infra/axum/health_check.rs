use axum::{Json, Router, routing::get};

pub async fn health_check() -> Json<bool> {
    Json(true)
}

pub trait HealthCheckRoutes {
    fn health_check_route(self) -> Self;
}

impl<S> HealthCheckRoutes for Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    fn health_check_route(self) -> Self {
        self.route("/health", get(health_check))
    }
}

#[cfg(test)]
mod tests {
    use crate::infra::axum::run_app_random_local_addr;

    use super::*;

    #[tokio::test]
    async fn test_health_check() {
        let router = Router::new().health_check_route();
        let port = run_app_random_local_addr(router).await.unwrap();

        let response = reqwest::Client::new()
            .get(format!("http://127.0.0.1:{port}/health"))
            .send()
            .await
            .expect("Failed to execute the request");

        println!("{response:?}");
        assert!(response.status().is_success());
        assert_eq!(response.content_length(), Some(4));
        assert_eq!(response.text().await.unwrap(), "true");
    }
}
