use crate::{
    error::AppError,
    state::{self, AppState},
};
use axum::{Json, extract::State};
use redis::Client;
use serde_json::{Value, json};

pub async fn client(valkey_url: &str) -> Result<Client, AppError> {
    let client = Client::open(valkey_url)?;

    Ok(client)
}

pub async fn health_valkey(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    let mut connection = state.valkey.get_multiplexed_async_connection().await?;

    let pong: String = redis::cmd("PING").query_async(&mut connection).await?;

    Ok(Json(json!({
        "status" : "ok",
        "valkey": pong
    })))
}
