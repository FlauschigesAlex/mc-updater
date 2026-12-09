use crate::minecraft::version::MinecraftVersion;

pub mod paper;

pub trait IProjectMeta {
    fn get_supported_versions(&self) -> Vec<MinecraftVersion>;
}