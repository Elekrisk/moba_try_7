use bevy::{prelude::*, };
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use wtransport::Endpoint;

mod native;

pub struct Server {
    pub endpoint: Endpoint<wtransport::endpoint::endpoint_side::Server>,
}

#[cfg(not(target_family = "wasm"))]
pub fn setup_server(port: u16) -> Server {
    let endpoint = native::new_server(port);
    Server { endpoint }
}

pub struct Client {
    pub endpoint: Endpoint<wtransport::endpoint::endpoint_side::Client>,
}

pub fn setup_client() -> Client {
    let endpoint = native::new_client();
    Client { endpoint }
}

pub trait ReadMessage {
    async fn read_message<T: DeserializeOwned>(&mut self) -> anyhow::Result<T>;
}
pub trait WriteMessage {
    async fn write_message<T: Serialize>(&mut self, msg: &T) -> anyhow::Result<()>;
}
