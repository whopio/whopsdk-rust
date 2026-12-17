pub use crate::prelude::*;

/// Metrics only. Sets the value's JSON type.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PlatformTrendsReportsResponseDataColumnsItemUnit {
    Money,
    Count,
    Rate,
    Seconds,
    Days,
    Weeks,
    Months,
    Years,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PlatformTrendsReportsResponseDataColumnsItemUnit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Money => serializer.serialize_str("money"),
            Self::Count => serializer.serialize_str("count"),
            Self::Rate => serializer.serialize_str("rate"),
            Self::Seconds => serializer.serialize_str("seconds"),
            Self::Days => serializer.serialize_str("days"),
            Self::Weeks => serializer.serialize_str("weeks"),
            Self::Months => serializer.serialize_str("months"),
            Self::Years => serializer.serialize_str("years"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PlatformTrendsReportsResponseDataColumnsItemUnit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "money" => Ok(Self::Money),
            "count" => Ok(Self::Count),
            "rate" => Ok(Self::Rate),
            "seconds" => Ok(Self::Seconds),
            "days" => Ok(Self::Days),
            "weeks" => Ok(Self::Weeks),
            "months" => Ok(Self::Months),
            "years" => Ok(Self::Years),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PlatformTrendsReportsResponseDataColumnsItemUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Money => write!(f, "money"),
            Self::Count => write!(f, "count"),
            Self::Rate => write!(f, "rate"),
            Self::Seconds => write!(f, "seconds"),
            Self::Days => write!(f, "days"),
            Self::Weeks => write!(f, "weeks"),
            Self::Months => write!(f, "months"),
            Self::Years => write!(f, "years"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
