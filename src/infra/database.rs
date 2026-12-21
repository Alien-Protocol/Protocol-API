use crate::error::AppError;
use sqlx::postgres::{PgPool, PgPoolOptions};

pub async fn connect(db_url: &str) -> Result<PgPool, AppError> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await?;

    Ok(pool)
}
