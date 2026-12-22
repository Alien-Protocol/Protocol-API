use std::{env, path::Path};

use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub valkey_url: String,
    pub port: u16,
}

impl Config {
    pub fn from_env() -> Result<Self, AppError> {
        let env_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".env");

        if env_path.is_file() {
            dotenvy::from_path(&env_path).map_err(|err| AppError::Internal {
                message: format!("Could not load .env file: {err}"),
            })?;
        }

        let database_url = required_env("DATABASE_URL")?;
        let port = optional_env("PORT")
            .map(|value| {
                value.parse::<u16>().map_err(|_| AppError::BadRequest {
                    message: "PORT must be a valid port".to_owned(),
                })
            })
            .transpose()?
            .unwrap_or(3000);

        if port == 0 {
            return Err(AppError::BadRequest {
                message: "PORT Number not be zero".to_owned(),
            });
        }

        let valkey_url = required_env("VALUEKEY_URL")?;

        Ok(Self {
            database_url,
            valkey_url,
            port,
        })
    }
}

fn optional_env(name: &str) -> Option<String> {
    env::var(name)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn required_env(name: &str) -> Result<String, AppError> {
    optional_env(name).ok_or_else(|| AppError::BadRequest {
        message: format!("Missing required environment variable: {name}"),
    })
}
