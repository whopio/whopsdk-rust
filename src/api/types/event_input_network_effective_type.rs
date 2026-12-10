pub use crate::prelude::*;

/// The class of the connection, as the Network Information API reports it.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EventInputNetworkEffectiveType {
    Slow2G,
    TwoG,
    ThreeG,
    FourG,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EventInputNetworkEffectiveType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Slow2G => serializer.serialize_str("slow-2g"),
            Self::TwoG => serializer.serialize_str("2g"),
            Self::ThreeG => serializer.serialize_str("3g"),
            Self::FourG => serializer.serialize_str("4g"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EventInputNetworkEffectiveType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "slow-2g" => Ok(Self::Slow2G),
            "2g" => Ok(Self::TwoG),
            "3g" => Ok(Self::ThreeG),
            "4g" => Ok(Self::FourG),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EventInputNetworkEffectiveType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Slow2G => write!(f, "slow-2g"),
            Self::TwoG => write!(f, "2g"),
            Self::ThreeG => write!(f, "3g"),
            Self::FourG => write!(f, "4g"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
