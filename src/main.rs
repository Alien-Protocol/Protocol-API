use axum::routing::get;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use crate::cofig

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address = SocketAddr::from(([0, 0, 0, 0], 3000));

    let listner = TcpListener::bind(address).await?;

    println!("Server is Running on http://localhost:{}", address.port());

    axum::serve(listner, get(health)).await?;

    Ok(())
}

async fn health() -> &'static str {
    "Hello Rustacien !!"
}
