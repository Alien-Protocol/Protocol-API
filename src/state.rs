use crate::infra::{database, valkey};
use crate::{config::Config, error::AppError};
use reqwest::Client;
use sqlx::PgPool;

#[derive(Debug, Clone)]
pub struct AppState {
    pub config: Config,
    pub database: PgPool,
    pub valkey: redis::Client,
    pub http_client: Client,
}

impl AppState {
    pub async fn new() -> Result<AppState, AppError> {
        let config = Config::from_env()?;

        let database = database::connect(&config.database_url).await?;

        let valkey = valkey::client(&config.valkey_url).await?;
        let http_client = Client::new();

        Ok(AppState {
            config,
            database,
            valkey,
            http_client,
        })
    }
}
