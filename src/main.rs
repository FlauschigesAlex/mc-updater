use crate::minecraft::providers::ServerProvider;
use crate::minecraft::providers::minecraft_providers::IMinecraftProvider;
use crate::request::send_raw_request;
use std::error::Error;
use std::fs::File;
use std::io::Write;

pub mod minecraft;
pub mod request;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let provider = ServerProvider::PAPER;
    let url = format!("{}/versions", provider.base_api_url());
    let response = send_raw_request(url).await?;

    let mut file = File::create_new("../output.json")?;
    file.write_all(response.as_bytes())?;
    Ok(())
}
