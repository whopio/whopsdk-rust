pub use crate::prelude::*;

/// Why the business declined the ad. `expired` means the business did not decide within 7 days. `null` unless `status` is `declined`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PostAdUpdatedPayloadDataDeclineReason {
    OffBrand,
    WrongOffer,
    Misleading,
    LowQuality,
    Other,
    Expired,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PostAdUpdatedPayloadDataDeclineReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::OffBrand => serializer.serialize_str("off_brand"),
            Self::WrongOffer => serializer.serialize_str("wrong_offer"),
            Self::Misleading => serializer.serialize_str("misleading"),
            Self::LowQuality => serializer.serialize_str("low_quality"),
            Self::Other => serializer.serialize_str("other"),
            Self::Expired => serializer.serialize_str("expired"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PostAdUpdatedPayloadDataDeclineReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "off_brand" => Ok(Self::OffBrand),
            "wrong_offer" => Ok(Self::WrongOffer),
            "misleading" => Ok(Self::Misleading),
            "low_quality" => Ok(Self::LowQuality),
            "other" => Ok(Self::Other),
            "expired" => Ok(Self::Expired),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PostAdUpdatedPayloadDataDeclineReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OffBrand => write!(f, "off_brand"),
            Self::WrongOffer => write!(f, "wrong_offer"),
            Self::Misleading => write!(f, "misleading"),
            Self::LowQuality => write!(f, "low_quality"),
            Self::Other => write!(f, "other"),
            Self::Expired => write!(f, "expired"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
