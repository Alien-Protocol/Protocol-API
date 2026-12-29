use soroban_client::Server;
use axum::extract::State;
use crate::{error::Return, state::AppState};

pub async fn client(State(state) : State<AppState>) -> Return<Server> {
     
    let server =  Server::new(&state.config.rpc_url , Option::default().unwrap())?;

    Ok(server)

}
