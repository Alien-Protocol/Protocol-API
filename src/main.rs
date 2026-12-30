use protocol_api::{app::app, state::AppState};
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,tower_http=debug")),
        )
        .init();

    let address = SocketAddr::from(([0, 0, 0, 0], 3000));

    let listner = TcpListener::bind(address).await?;

    let state = AppState::new().await?;
    let router = app(state).await;

    tracing::info!(%address, "Server is running");

    axum::serve(listner, router).await?;

    Ok(())
}
