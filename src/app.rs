use crate::router::router;
use crate::state::AppState;
use axum::{
    Json,
    routing::{Router, get},
};
use reqwest::{Method, header};
use serde::Serialize;
use tower_http::{
    cors::CorsLayer,
    trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer},
};
use tracing::Level;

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
    let cors = CorsLayer::new()
        .allow_credentials(true)
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::PUT,
            Method::QUERY,
        ])
        .allow_origin(["http://localhost:3000".parse().unwrap()]);

    let trace = TraceLayer::new_for_http()
        .make_span_with(DefaultMakeSpan::new().include_headers(true))
        .on_response(DefaultOnResponse::new().level(Level::INFO));

    Router::new()
        .route("/", get(root_handler))
        .merge(router())
        .layer(cors)
        .layer(trace)
        .with_state(state)
}
