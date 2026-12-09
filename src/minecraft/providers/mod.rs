use crate::minecraft::providers::minecraft_providers::IMinecraftProvider;

pub mod minecraft_providers;
pub mod meta;

#[derive(Debug)]
pub enum ServerProvider {
    PAPER,
    VELOCITY,
}

impl IMinecraftProvider for ServerProvider {
    fn base_api_url(&self) -> &str {
        match self {
            ServerProvider::PAPER => "https://fill.papermc.io/v3/projects/paper",
            ServerProvider::VELOCITY => "https://fill.papermc.io/v3/projects/velocity",
        }
    }
}