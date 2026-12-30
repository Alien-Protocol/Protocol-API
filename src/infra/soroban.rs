use crate::error::Return;
use soroban_client::Server;

pub async fn client(rpc_url: &str) -> Return<Server> {
    let server = Server::new(rpc_url, Default::default())?;

    Ok(server)
}
