use axum::{
    Json,
    routing::{Router, get},
};
use serde::Serialize;

use crate::state::AppState;

#[derive(Debug, Clone, Serialize)]
pub struct RootResponce {
    pub status: &'static str,
    pub message: &'static str,
}

async fn health() -> Json<RootResponce> {
    Json(RootResponce {
        status: "Ok",
        message: "▄︻テ══━一💥",
    })
}

pub async fn app(state: AppState) -> Router {
    Router::new().route("/", get(health)).with_state(state)
}
