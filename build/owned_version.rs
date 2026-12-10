use std::{
    cmp::Ordering, fmt::{self, Debug, Display, Formatter}, ops::Deref,
};

use lenient_version::Version;
use serde::Deserialize;

pub struct OwnedVersion {
    value: Version<'static>,
    source: String,
}

impl OwnedVersion {
    pub fn parse(source: impl Into<String>) -> anyhow::Result<Self> {
        let source = source.into();
        let s: &'static str = unsafe { &*(source.as_str() as *const str) };
        let value = Version::parse(s)
            .map_err(|e| anyhow::anyhow!("Failed to parse version '{}': {}", source, e))?;
        Ok(Self { value, source })
    }
}

impl Deref for OwnedVersion {
    type Target = Version<'static>;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl Clone for OwnedVersion {
    fn clone(&self) -> Self {
        Self::parse(self.source.clone()).expect("string was already parsed successfully")
    }
}

impl PartialEq for OwnedVersion {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for OwnedVersion {}

impl PartialOrd for OwnedVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for OwnedVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl Debug for OwnedVersion {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Debug::fmt(&self.value, f)
    }
}

impl Display for OwnedVersion {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.value, f)
    }
}

impl<'de> Deserialize<'de> for OwnedVersion {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::parse(String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}
