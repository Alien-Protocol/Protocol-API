use std::time::Instant;

use crate::error::Return;
use crate::state::AppState;
use axum::{Json, extract::State};
use serde_json::{Value, json};

pub async fn health(State(state): State<AppState>) -> Return<Json<Value>> {
    let start = Instant::now();

    // Valkey health check
    let mut connection = state.valkey.get_multiplexed_async_connection().await?;

    let _pong: String = redis::cmd("PING").query_async(&mut connection).await?;

    let mid = start.elapsed().as_secs_f64() * 1000.0;

    // Database health check
    sqlx::query("SELECT 1").execute(&state.database).await?;

    let finish = start.elapsed().as_secs_f64() * 1000.0;

    Ok(Json(json!({
        "status": "ok",
        "description" : "Database and Cache service health !!",
        "valkey_latency": format!("{:.2} ms", mid),
        "database_latency": format!("{:.2} ms", finish - mid),
        "total_latency": format!("{:.2} ms", finish)
    })))
}
