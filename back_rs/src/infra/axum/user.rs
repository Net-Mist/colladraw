use anyhow::anyhow;
use axum::{
    Json, Router,
    extract::{FromRef, State},
    routing::post,
};
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::infra::{self, axum::AppError};

#[derive(Clone)]
pub struct UserState {
    pub db_connection_pool: sqlx::Pool<sqlx::Sqlite>,
}

pub trait UserRoutes: Sized {
    fn user_routes(self) -> Self;
}

impl<S> UserRoutes for Router<S>
where
    S: Clone + Send + Sync + 'static,
    UserState: FromRef<S>,
{
    fn user_routes(self) -> Self {
        self.route("/user/create", post(create_user))
            .route("/user/login", post(login_user))
            .route("/user/login_or_create", post(login_or_create_user))
    }
}

#[derive(Serialize, Deserialize)]
pub struct CreateUser {
    pub name: String,
}

#[axum::debug_handler]
pub async fn create_user(
    State(user_state): State<UserState>,
    Json(payload): Json<CreateUser>,
) -> Result<String, AppError> {
    match infra::sqlx::create_user(&user_state.db_connection_pool, &payload.name).await {
        Ok(user_id) => Ok(user_id.to_string()),
        Err(e) => Err(AppError::from(anyhow!("database op failed: {}", e))),
    }
}

#[derive(Serialize, Deserialize)]
pub struct LoginUser {
    pub name: String,
}

#[axum::debug_handler]
pub async fn login_user(
    State(user_state): State<UserState>,
    Json(payload): Json<LoginUser>,
) -> Result<String, AppError> {
    info!("calling login_user with name: {}", payload.name);
    match infra::sqlx::get_user_id(&user_state.db_connection_pool, &payload.name).await {
        Ok(user_id) => Ok(user_id.to_string()),
        Err(e) => Err(AppError::from(anyhow!("Failed to login user: {}", e))),
    }
}

pub async fn login_or_create_user(
    State(user_state): State<UserState>,
    Json(payload): Json<LoginUser>,
) -> Result<String, AppError> {
    info!("calling login_or_create_user with name: {}", payload.name);

    match infra::sqlx::get_user_id(&user_state.db_connection_pool, &payload.name).await {
        Ok(user_id) => Ok(user_id.to_string()),
        Err(_) => {
            match infra::sqlx::create_user(&user_state.db_connection_pool, &payload.name).await {
                Ok(user_id) => Ok(user_id.to_string()),
                Err(e) => Err(AppError::from(anyhow!("Failed to create user: {}", e))),
            }
        }
    }
}

#[cfg(test)]
mod tests {

    use crate::infra::{
        axum::run_app_random_local_addr,
        sqlx::{create_connection_pool, create_tables, tests::tmp_db_path},
    };
    use reqwest::StatusCode;

    use super::*;

    async fn init_db() -> sqlx::Pool<sqlx::Sqlite> {
        let db_path = tmp_db_path();
        let pool = create_connection_pool(&db_path).await.unwrap();
        create_tables(&pool).await.unwrap();
        pool
    }

    async fn start_server() -> u16 {
        let pool = init_db().await;
        let state = UserState {
            db_connection_pool: pool,
        };
        let router = Router::new().user_routes().with_state(state);

        run_app_random_local_addr(router).await.unwrap()
    }

    async fn create_alice(port: u16) -> reqwest::Response {
        let client = reqwest::Client::new();

        client
            .post(format!("http://localhost:{port}/user/create"))
            .json(&CreateUser {
                name: "Alice".into(),
            })
            .send()
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn test_create_user() {
        let port = start_server().await;
        let res = create_alice(port).await;
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(res.text().await.unwrap(), "1");

        // Try to create the same user again, should fail
        let res = create_alice(port).await;
        assert_eq!(res.status(), 500);
        assert_eq!(
            res.text().await.unwrap(),
            "Something went wrong: database op failed: Failed to create user Alice"
        );
    }

    #[tokio::test]
    async fn test_login_user() {
        let port = start_server().await;
        let _res = create_alice(port).await;

        let client = reqwest::Client::new();
        let res = client
            .post(format!("http://localhost:{port}/user/login"))
            .json(&LoginUser {
                name: "Alice".into(),
            })
            .send()
            .await
            .unwrap();

        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(res.text().await.unwrap(), "1");
    }
}
