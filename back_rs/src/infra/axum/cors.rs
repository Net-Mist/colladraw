use axum::Router;

pub trait AddCors {
    fn add_cors_any_origin(self) -> Self;
}

impl<S> AddCors for Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    fn add_cors_any_origin(self) -> Self {
        self.layer(
            tower_http::cors::CorsLayer::new()
                .allow_origin(tower_http::cors::Any)
                .allow_methods(tower_http::cors::Any)
                .allow_headers(tower_http::cors::Any),
        )
    }
}
