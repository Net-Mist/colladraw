use crate::domain::{RunnerStatus, ServingModel};
use anyhow::{Result, bail};
use reqwest::Client;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tokio::task::JoinSet;
use tokio::time::{Instant, interval_at};
use tracing::{error, warn};

#[derive(Debug, Clone)]
pub struct RunnerManager {
    client: Client,
    runners: Arc<RwLock<Vec<RunnerStatus>>>,
}

impl RunnerManager {
    pub fn new(runner_urls: Vec<String>) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .expect("Failed to create HTTP client");

        let runners = runner_urls.into_iter().map(RunnerStatus::new).collect();

        Self {
            client,
            runners: Arc::new(RwLock::new(runners)),
        }
    }

    pub async fn get_runners(&self) -> Vec<RunnerStatus> {
        self.runners.read().await.clone()
    }

    pub async fn find_healthy_runner_for_model(&self, model_name: &str) -> Vec<String> {
        let runners = self.runners.read().await;
        runners
            .iter()
            .filter(|runner| runner.healthy && runner.serve_model(model_name))
            .map(|runner| runner.url.clone())
            .collect()
    }

    pub async fn start_health_checker(&self) {
        let runners = Arc::clone(&self.runners);
        let client = self.client.clone();

        tokio::spawn(async move {
            // Initial health check
            update_runners_health(&client, &runners).await;
            query_runners_models(&client, &runners).await;

            // Start periodic health checking
            let mut interval = interval_at(
                Instant::now() + Duration::from_secs(30),
                Duration::from_secs(30),
            );

            loop {
                interval.tick().await;
                update_runners_health(&client, &runners).await;
            }
        });
    }
}

async fn query_runner_models(client: &Client, runner_url: &str) -> Result<Vec<ServingModel>> {
    let response = client.get(format!("{runner_url}/models")).send().await?;
    if !response.status().is_success() {
        bail!(
            "Failed to fetch models from {}: status {}",
            runner_url,
            response.status()
        );
    }
    let models = response.json::<Vec<ServingModel>>().await?;
    Ok(models)
}

async fn query_runners_models(client: &Client, runners: &Arc<RwLock<Vec<RunnerStatus>>>) {
    let urls: Vec<String> = {
        let runners_guard = runners.read().await;
        runners_guard.iter().map(|r| r.url.clone()).collect()
    };
    let mut set = JoinSet::new();
    for (i, url) in urls.into_iter().enumerate() {
        let client = client.clone();
        set.spawn(async move { (i, query_runner_models(&client, &url).await) });
    }
    let outputs = set.join_all().await;
    let mut runners_guard = runners.write().await;
    for (i, models) in outputs.into_iter() {
        runners_guard[i].models = models.unwrap_or_else(|e| {
            warn!(
                "Failed to fetch models for runner {}, error: {}",
                runners_guard[i].url, e
            );
            vec![]
        });
    }
}

async fn update_runners_health(client: &Client, runners: &Arc<RwLock<Vec<RunnerStatus>>>) {
    let urls: Vec<String> = {
        let runners_guard = runners.read().await;
        runners_guard.iter().map(|r| r.url.clone()).collect()
    };

    let mut set = JoinSet::new();
    for (i, url) in urls.into_iter().enumerate() {
        let client = client.clone();
        set.spawn(async move { (i, check_runner_health(&client, &url).await) });
    }
    let health_results = set.join_all().await;

    let mut runners_guard = runners.write().await;
    for (i, healthy) in health_results.into_iter() {
        runners_guard[i].healthy = healthy.unwrap_or_else(|e| {
            error!(
                "Health check failed for runner {}, error: {}",
                runners_guard[i].url, e
            );
            false
        });
    }
}

async fn check_runner_health(client: &Client, runner_url: &str) -> Result<bool> {
    let response = client.get(format!("{runner_url}/health")).send().await?;
    if !response.status().is_success() {
        bail!(
            "Runner {} health check failed with status code {}",
            runner_url,
            response.status()
        );
    }
    let health: bool = response.json().await?;
    Ok(health)
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, vec};

    use axum::Router;

    use crate::infra::axum::{
        health_check::HealthCheckRoutes,
        model_runner::{ModelRunnerRoutes, RunnerState},
    };

    use super::*;
    use crate::{
        domain::ColladrawType::{Image, Text},
        infra::axum::run_app_random_local_addr,
    };

    fn get_state() -> RunnerState {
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

    async fn start_model_runner() -> u16 {
        let state = get_state();
        let router = Router::new()
            .fake_kontext_model_route()
            .list_models_route()
            .health_check_route()
            .with_state(state);

        run_app_random_local_addr(router).await.unwrap()
    }

    async fn start_model_runner_broken() -> u16 {
        let state = get_state();
        let router = Router::new()
            .fake_kontext_model_route()
            .list_models_route()
            .with_state(state);

        run_app_random_local_addr(router).await.unwrap()
    }

    #[tokio::test]
    async fn test_check_runner_health() {
        let port = start_model_runner().await;
        let client = reqwest::Client::new();
        let url = format!("http://localhost:{port}");
        let result = check_runner_health(&client, &url).await.unwrap();
        assert!(result, "Runner should be healthy");
    }

    #[tokio::test]
    async fn test_update_runners_health() {
        let port1 = start_model_runner().await;
        let port2 = start_model_runner().await;
        let port3 = start_model_runner().await;
        let port4 = start_model_runner_broken().await;

        let runner_status = Arc::new(RwLock::new(vec![
            RunnerStatus::new(format!("http://localhost:{port1}")),
            RunnerStatus::new(format!("http://localhost:{port2}")),
            RunnerStatus::new(format!("http://localhost:{port3}")),
            RunnerStatus::new(format!("http://localhost:{port4}")),
        ]));

        let client = reqwest::Client::new();
        update_runners_health(&client, &runner_status).await;

        assert!(
            runner_status.read().await[0].healthy,
            "Runner 1 should be healthy"
        );
        assert!(
            runner_status.read().await[1].healthy,
            "Runner 2 should be healthy"
        );
        assert!(
            runner_status.read().await[2].healthy,
            "Runner 3 should be healthy"
        );
        assert!(
            !runner_status.read().await[3].healthy,
            "Runner 4 should be unhealthy"
        );
    }
}
