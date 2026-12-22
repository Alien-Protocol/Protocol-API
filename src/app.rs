use crate::infra::valkey::health_valkey;
use crate::state::AppState;
use axum::{
    Json,
    routing::{Router, get},
};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct RootResponce {
    pub status: &'static str,
    pub message: &'static str,
}

async fn root_handler() -> Json<RootResponce> {
    Json(RootResponce {
        status: "Ok",
        message: "▄︻テ══━一💥",
    })
}

pub async fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(root_handler))
        .route("/health", get(health_valkey))
        .with_state(state)
}
