pub mod serializer;


#[derive(Debug)]
pub struct MinecraftVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: Option<u32>,
}