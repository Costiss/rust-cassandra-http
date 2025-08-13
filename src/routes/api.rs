use axum::{routing::get, Router};

use crate::{
    container::AppContainer,
    handlers::{health, users},
};

pub fn create_routes(container: AppContainer) -> Router {
    Router::new()
        .route("/health", get(health::health_check))
        .merge(users::create_routes(&container))
}
