use anyhow::Result;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub lobby_server: LobbyServer,
}

#[derive(Debug, Deserialize)]
pub struct LobbyServer {
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_port_range")]
    pub game_server_port_range: PortRange,
}

impl Default for LobbyServer {
    fn default() -> Self {
        Self {
            port: default_port(),
            game_server_port_range: default_port_range(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct PortRange {
    start: u16,
    end: u16,
}

fn default_port() -> u16 {
    47654
}

fn default_port_range() -> PortRange {
    PortRange {
        start: 47700,
        end: 47800,
    }
}

pub fn read_config() -> Result<Config> {
    let path = "./config.toml";
    let contents = std::fs::read_to_string(path)?;
    let config = toml::from_str::<Config>(&contents)?;

    Ok(config)
}
