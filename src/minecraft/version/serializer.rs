use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde::de::Error;
use crate::minecraft::version::MinecraftVersion;

impl Serialize for MinecraftVersion {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut str = format!("{}.{}", self.major, self.minor);
        if let Some(patch) = self.patch {
            str.push_str(&format!(".{}", patch));
        }

        serializer.serialize_str(&str)
    }
}

impl<'de> Deserialize<'de> for MinecraftVersion {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let version = String::deserialize(deserializer)?;
        let mut parts = version.split('.');
        let (Some(major), Some(minor), patch, None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(D::Error::custom(
                "expected major.minor or major.minor.patch",
            ));
        };

        Ok(Self {
            major: major.parse().map_err(D::Error::custom)?,
            minor: minor.parse().map_err(D::Error::custom)?,
            patch: patch
                .map(str::parse)
                .transpose()
                .map_err(D::Error::custom)?,
        })
    }
}
