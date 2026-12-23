use crate::{error::AppError, state::AppState};
use axum::{Json, extract::State};
use redis::Client;
use serde_json::{Value, json};

pub async fn client(valkey_url: &str) -> Result<Client, AppError> {
    let client = Client::open(valkey_url)?;

    Ok(client)
}
