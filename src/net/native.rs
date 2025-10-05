use std::net::{Ipv4Addr, SocketAddr};

use serde::{Serialize, de::DeserializeOwned};
use wtransport::{
    Endpoint, RecvStream, SendStream,
    endpoint::endpoint_side::{Client, Server},
};

use crate::net::{ReadMessage, WriteMessage};

pub fn new_server(port: u16) -> Endpoint<Server> {
    let identity = wtransport::Identity::self_signed(["localhost", "127.0.0.1", "::1"]).unwrap();
    let cfg = wtransport::ServerConfig::builder()
        .with_bind_address(SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), port))
        .with_identity(identity)
        .build();
    
    wtransport::Endpoint::server(cfg).unwrap()
}

pub fn new_client() -> Endpoint<Client> {
    let cfg = wtransport::ClientConfig::builder()
        .with_bind_default()
        .with_no_cert_validation()
        .build();

    wtransport::Endpoint::client(cfg).unwrap()
}

impl ReadMessage for RecvStream {
    async fn read_message<T: DeserializeOwned>(&mut self) -> anyhow::Result<T> {
        let mut len_buffer = [0; std::mem::size_of::<usize>()];
        self.read_exact(&mut len_buffer).await?;
        let len = usize::from_be_bytes(len_buffer);
        let mut buffer = vec![0; len];
        self.read_exact(&mut buffer).await?;
        Ok(serde_json::from_slice(&buffer)?)
    }
}
impl WriteMessage for SendStream {
    async fn write_message<T: Serialize>(&mut self, msg: &T) -> anyhow::Result<()> {
        todo!()
    }
}
