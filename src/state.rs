use crate::infra::{database, soroban, valkey};
use crate::{config::Config, error::AppError};
use reqwest::Client;
use soroban_client::Server;
use sqlx::PgPool;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct AppState {
    pub config: Config,
    pub database: PgPool,
    pub valkey: redis::Client,
    pub stellar: Arc<Server>,
    pub http_client: Client,
}

impl AppState {
    pub async fn new() -> Result<AppState, AppError> {
        let config = Config::from_env()?;

        let database = database::connect(&config.database_url).await?;

        let valkey = valkey::client(&config.valkey_url).await?;
        let http_client = Client::new();

        let stellar = Arc::new(soroban::client(&config.rpc_url).await?);

        Ok(AppState {
            config,
            database,
            valkey,
            stellar,
            http_client,
        })
    }
}
