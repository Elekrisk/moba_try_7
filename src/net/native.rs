use std::net::{IpAddr, Ipv4Addr, SocketAddr};

pub fn new_server() {
    let identity = wtransport::Identity::self_signed(&["localhost", "127.0.0.1", "::1"]).unwrap();
    let cfg = xwt_wtransport::wtransport::ServerConfig::builder()
        .with_bind_address(SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), 47766))
        .with_identity(identity)
        .build();
    let endpoint = xwt_wtransport::wtransport::Endpoint::server(cfg).unwrap();
    let endpoint = xwt_wtransport::Endpoint(endpoint);
    let endpoint = xwt_erased::Server::new(endpoint);
}
