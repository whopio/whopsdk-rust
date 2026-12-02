pub use crate::prelude::*;

/// The object that shows the ad group's ads. Required in a `physical` campaign.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateAdGroupsRequestMedium {
    Billboard,
    Screen,
    Poster,
    Bus,
    Truck,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateAdGroupsRequestMedium {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Billboard => serializer.serialize_str("billboard"),
            Self::Screen => serializer.serialize_str("screen"),
            Self::Poster => serializer.serialize_str("poster"),
            Self::Bus => serializer.serialize_str("bus"),
            Self::Truck => serializer.serialize_str("truck"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateAdGroupsRequestMedium {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "billboard" => Ok(Self::Billboard),
            "screen" => Ok(Self::Screen),
            "poster" => Ok(Self::Poster),
            "bus" => Ok(Self::Bus),
            "truck" => Ok(Self::Truck),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateAdGroupsRequestMedium {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Billboard => write!(f, "billboard"),
            Self::Screen => write!(f, "screen"),
            Self::Poster => write!(f, "poster"),
            Self::Bus => write!(f, "bus"),
            Self::Truck => write!(f, "truck"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
