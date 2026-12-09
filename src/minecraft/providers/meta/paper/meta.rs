use crate::minecraft::providers::meta::IProjectMeta;
use crate::minecraft::providers::meta::paper::PaperProjectMeta;
use crate::minecraft::version::MinecraftVersion;

impl IProjectMeta for PaperProjectMeta {
    fn get_supported_versions(&self) -> Vec<MinecraftVersion> {
        todo!()
    }
}