use std::{env, path::Path};

use crate::error::{AppError, Return};

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub valkey_url: String,
    pub port: u16,
    pub rpc_url: String,
    pub contract_ids: [String; 4],
}

impl Config {
    pub fn from_env() -> Return<Self> {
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

        let rpc_url = required_env("RPC_URL")?;

        let contract_ids: [String; 4] = required_listed_env("CONTRACT_IDS")?;

        Ok(Self {
            database_url,
            valkey_url,
            port,
            rpc_url,
            contract_ids,
        })
    }
}

fn optional_env(name: &str) -> Option<String> {
    env::var(name)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn required_env(name: &str) -> Return<String> {
    optional_env(name).ok_or_else(|| AppError::BadRequest {
        message: format!("Missing required environment variable: {name}"),
    })
}

fn required_listed_env(name: &str) -> Return<[String; 4]> {
    let values: Vec<String> = required_env(name)?
        .split(',')
        .map(|v| v.trim().to_owned())
        .collect();

    if values.iter().any(|v| v.is_empty()) {
        return Err(AppError::BadRequest {
            message: format!("{name} must not contain empty values"),
        });
    }

    values
        .try_into()
        .map_err(|v: Vec<String>| AppError::BadRequest {
            message: format!("{name} must contrain exact 4 values , got {}", v.len()),
        })
}
 