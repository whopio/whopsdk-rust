pub use crate::prelude::*;

/// How fast the funds should arrive. `instant` is only accepted when the account and payout method are eligible. Otherwise, the payout is rejected. A US bank account saved once can be paid at either speed: `standard` goes over ACH and `instant` over RTP, which the bank must support.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreatePayoutsRequestSpeed {
    Standard,
    Instant,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreatePayoutsRequestSpeed {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Standard => serializer.serialize_str("standard"),
            Self::Instant => serializer.serialize_str("instant"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreatePayoutsRequestSpeed {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "standard" => Ok(Self::Standard),
            "instant" => Ok(Self::Instant),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreatePayoutsRequestSpeed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Standard => write!(f, "standard"),
            Self::Instant => write!(f, "instant"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
