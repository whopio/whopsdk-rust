pub use crate::prelude::*;

/// Intended use for this hashed customer list: `targeting`, `lookalike_seed`, or `exclusion`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AudienceHashedFileDownloadPurpose {
    Targeting,
    LookalikeSeed,
    Exclusion,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AudienceHashedFileDownloadPurpose {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Targeting => serializer.serialize_str("targeting"),
            Self::LookalikeSeed => serializer.serialize_str("lookalike_seed"),
            Self::Exclusion => serializer.serialize_str("exclusion"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AudienceHashedFileDownloadPurpose {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "targeting" => Ok(Self::Targeting),
            "lookalike_seed" => Ok(Self::LookalikeSeed),
            "exclusion" => Ok(Self::Exclusion),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AudienceHashedFileDownloadPurpose {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Targeting => write!(f, "targeting"),
            Self::LookalikeSeed => write!(f, "lookalike_seed"),
            Self::Exclusion => write!(f, "exclusion"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
