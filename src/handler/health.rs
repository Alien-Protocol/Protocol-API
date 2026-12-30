use std::time::Instant;

use crate::error::{AppError, Return};
use crate::state::AppState;
use axum::{Json, extract::State};

#[derive(Debug, serde::Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub description: String,
    pub valkey_latency: String,
    pub database_latency: String,
    pub stellar_rpc_latency: String,
}

pub async fn health(State(state): State<AppState>) -> Return<Json<HealthResponse>> {
    // Valkey health check
    let valkey_check = async {
        let start = Instant::now();

        let mut connection = state.valkey.get_multiplexed_async_connection().await?;

        let _pong: String = redis::cmd("PING").query_async(&mut connection).await?;

        Ok::<f64, crate::error::AppError>(start.elapsed().as_secs_f64() * 1000.0)
    };

    // Database health check
    let database_check = async {
        let start = Instant::now();

        sqlx::query("SELECT 1").execute(&state.database).await?;

        Ok::<f64, crate::error::AppError>(start.elapsed().as_secs_f64() * 1000.0)
    };

    let stellar_health_check = async {
        let start = Instant::now();
        let health = state.stellar.get_health().await?;

        if health.status != "healthy" {
            return Err(AppError::StellarError {
                message: format!("stellar rpc is unhealthy{}", health.status),
            });
        }

        Ok::<f64, AppError>(start.elapsed().as_secs_f64() * 1000.0)
    };

    // Execute both concurrently
    let (valkey_latency, database_latency, stellar_rpc_latency) =
        tokio::try_join!(valkey_check, database_check, stellar_health_check)?;

    Ok(Json(HealthResponse {
        status: "ok".to_owned(),
        description: "Database and Cache service health !!".to_owned(),
        valkey_latency: format!("{:.2} ms", valkey_latency),
        database_latency: format!("{:.2} ms", database_latency),
        stellar_rpc_latency: format!("{:.2}ms", stellar_rpc_latency),
    }))
}
