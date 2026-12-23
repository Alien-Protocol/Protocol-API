use crate::router::router;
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
        .merge(router())
        .with_state(state)
}
