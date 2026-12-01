pub use crate::prelude::*;

/// Accepted only when it matches the campaign's current type, so a read can be sent back unchanged. The type is fixed at creation.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpdateAdCampaignsRequestCampaignType {
    Standard,
    Search,
    Physical,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UpdateAdCampaignsRequestCampaignType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Standard => serializer.serialize_str("standard"),
            Self::Search => serializer.serialize_str("search"),
            Self::Physical => serializer.serialize_str("physical"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UpdateAdCampaignsRequestCampaignType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "standard" => Ok(Self::Standard),
            "search" => Ok(Self::Search),
            "physical" => Ok(Self::Physical),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UpdateAdCampaignsRequestCampaignType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Standard => write!(f, "standard"),
            Self::Search => write!(f, "search"),
            Self::Physical => write!(f, "physical"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
