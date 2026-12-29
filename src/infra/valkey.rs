use crate::error::AppError;
use redis::Client;

pub async fn client(valkey_url: &str) -> Result<Client, AppError> {
    let client = Client::open(valkey_url)?;

    Ok(client)
}
