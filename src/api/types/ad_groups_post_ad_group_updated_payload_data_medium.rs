pub use crate::prelude::*;

/// The object that shows the ad group's ads. `null` outside a `physical` campaign.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PostAdGroupUpdatedPayloadDataMedium {
    Blimp,
    Billboard,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PostAdGroupUpdatedPayloadDataMedium {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Blimp => serializer.serialize_str("blimp"),
            Self::Billboard => serializer.serialize_str("billboard"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PostAdGroupUpdatedPayloadDataMedium {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "blimp" => Ok(Self::Blimp),
            "billboard" => Ok(Self::Billboard),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PostAdGroupUpdatedPayloadDataMedium {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Blimp => write!(f, "blimp"),
            Self::Billboard => write!(f, "billboard"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
