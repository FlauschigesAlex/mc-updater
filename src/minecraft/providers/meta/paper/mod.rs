pub mod meta;

use crate::minecraft::version::MinecraftVersion;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct PaperProjectMeta {
    pub versions: Vec<MinecraftVersion>
}

pub struct PaperProjectMetaEntry {
    
    pub builds: Vec<u32>,
}

pub struct PaperProjectMetaVersionInfo {
    
}