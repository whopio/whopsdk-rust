pub use crate::prelude::*;

/// What the entry is broken down by.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ReportStatsAdsRequestBreakdownsItemDimension {
    Age,
    Gender,
    Country,
    Device,
    OperatingSystem,
    Placement,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ReportStatsAdsRequestBreakdownsItemDimension {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Age => serializer.serialize_str("age"),
            Self::Gender => serializer.serialize_str("gender"),
            Self::Country => serializer.serialize_str("country"),
            Self::Device => serializer.serialize_str("device"),
            Self::OperatingSystem => serializer.serialize_str("operating_system"),
            Self::Placement => serializer.serialize_str("placement"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ReportStatsAdsRequestBreakdownsItemDimension {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "age" => Ok(Self::Age),
            "gender" => Ok(Self::Gender),
            "country" => Ok(Self::Country),
            "device" => Ok(Self::Device),
            "operating_system" => Ok(Self::OperatingSystem),
            "placement" => Ok(Self::Placement),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ReportStatsAdsRequestBreakdownsItemDimension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Age => write!(f, "age"),
            Self::Gender => write!(f, "gender"),
            Self::Country => write!(f, "country"),
            Self::Device => write!(f, "device"),
            Self::OperatingSystem => write!(f, "operating_system"),
            Self::Placement => write!(f, "placement"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
