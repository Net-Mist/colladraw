use crate::domain::{RunnerStatus, ServingModel};
use reqwest::Client;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tokio::time::{interval_at, Instant};
use tracing::{error, warn};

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
        
        let runners = runner_urls
            .into_iter()
            .map(RunnerStatus::new)
            .collect();
        
        Self {
            client,
            runners: Arc::new(RwLock::new(runners)),
        }
    }
    
    pub async fn get_runners(&self) -> Vec<RunnerStatus> {
        self.runners.read().await.clone()
    }
    
    pub async fn find_healthy_runner_for_model(&self, model_name: &str) -> Option<String> {
        let runners = self.runners.read().await;
        runners
            .iter()
            .find(|runner| runner.healthy && runner.serve_model(model_name))
            .map(|runner| runner.url.clone())
    }
    
    pub async fn start_health_checker(&self) {
        let runners = Arc::clone(&self.runners);
        let client = self.client.clone();
        
        tokio::spawn(async move {
            // Initial health check
            Self::update_runners_health(&client, &runners).await;
            Self::query_runners_models(&client, &runners).await;
            
            // Start periodic health checking
            let mut interval = interval_at(
                Instant::now() + Duration::from_secs(30),
                Duration::from_secs(30)
            );
            
            loop {
                interval.tick().await;
                Self::update_runners_health(&client, &runners).await;
            }
        });
    }
    
    async fn check_runner_health(client: &Client, runner_url: &str) -> bool {
        match client.get(&format!("{}/health", runner_url)).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    true
                } else {
                    error!(
                        "Runner {} health check failed with status code {}",
                        runner_url,
                        response.status()
                    );
                    false
                }
            }
            Err(e) => {
                if e.is_connect() {
                    warn!("Runner {} is not reachable: {}", runner_url, e);
                } else if e.is_timeout() {
                    warn!("Runner {} health check timed out", runner_url);
                } else {
                    error!("Runner {} health check failed: {}", runner_url, e);
                }
                false
            }
        }
    }
    
    async fn update_runners_health(client: &Client, runners: &Arc<RwLock<Vec<RunnerStatus>>>) {
        let urls: Vec<String> = {
            let runners_guard = runners.read().await;
            runners_guard.iter().map(|r| r.url.clone()).collect()
        };
        
        let health_results = futures_util::future::join_all(
            urls.iter().map(|url| Self::check_runner_health(client, url))
        ).await;
        
        let mut runners_guard = runners.write().await;
        for (i, healthy) in health_results.into_iter().enumerate() {
            runners_guard[i].healthy = healthy;
        }
    }
    
    async fn query_runner_models(client: &Client, runner_url: &str) -> Option<Vec<ServingModel>> {
        match client.get(&format!("{}/models", runner_url)).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    match response.json::<Vec<ServingModel>>().await {
                        Ok(models) => Some(models),
                        Err(e) => {
                            error!("Failed to parse models from {}: {}", runner_url, e);
                            None
                        }
                    }
                } else {
                    error!(
                        "Failed to fetch models from {}: status {}",
                        runner_url,
                        response.status()
                    );
                    None
                }
            }
            Err(e) => {
                if e.is_connect() {
                    warn!("Runner {} is not reachable when querying models: {}", runner_url, e);
                } else if e.is_timeout() {
                    warn!("Query to {} timed out", runner_url);
                } else {
                    error!("Error querying models from {}: {}", runner_url, e);
                }
                None
            }
        }
    }
    
    async fn query_runners_models(client: &Client, runners: &Arc<RwLock<Vec<RunnerStatus>>>) {
        let urls: Vec<String> = {
            let runners_guard = runners.read().await;
            runners_guard.iter().map(|r| r.url.clone()).collect()
        };
        
        let model_results = futures_util::future::join_all(
            urls.iter().map(|url| Self::query_runner_models(client, url))
        ).await;
        
        let mut runners_guard = runners.write().await;
        for (i, models) in model_results.into_iter().enumerate() {
            runners_guard[i].models = models.unwrap_or_default();
        }
    }
}
