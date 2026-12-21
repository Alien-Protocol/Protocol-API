use protocol_api::{app::app, state::AppState};
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address = SocketAddr::from(([0, 0, 0, 0], 3000));

    let listner = TcpListener::bind(address).await?;

    let state = AppState::new().await?;
    let router = app(state).await;

    println!("Server is Running on http://localhost:{}", address.port());

    axum::serve(listner, router).await?;

    Ok(())
}
