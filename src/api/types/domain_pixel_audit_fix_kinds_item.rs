pub use crate::prelude::*;

/// The parts of the site or campaign the fix changes. Empty for older fixes.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DomainPixelAuditFixKindsItem {
    Tracking,
    Goal,
    LandingPage,
    Budget,
    Offer,
    Settings,
    CostTarget,
    NetworkCopy,
    CopyDelivery,
    Delivery,
    Creative,
    Other,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for DomainPixelAuditFixKindsItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Tracking => serializer.serialize_str("tracking"),
            Self::Goal => serializer.serialize_str("goal"),
            Self::LandingPage => serializer.serialize_str("landing_page"),
            Self::Budget => serializer.serialize_str("budget"),
            Self::Offer => serializer.serialize_str("offer"),
            Self::Settings => serializer.serialize_str("settings"),
            Self::CostTarget => serializer.serialize_str("cost_target"),
            Self::NetworkCopy => serializer.serialize_str("network_copy"),
            Self::CopyDelivery => serializer.serialize_str("copy_delivery"),
            Self::Delivery => serializer.serialize_str("delivery"),
            Self::Creative => serializer.serialize_str("creative"),
            Self::Other => serializer.serialize_str("other"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for DomainPixelAuditFixKindsItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "tracking" => Ok(Self::Tracking),
            "goal" => Ok(Self::Goal),
            "landing_page" => Ok(Self::LandingPage),
            "budget" => Ok(Self::Budget),
            "offer" => Ok(Self::Offer),
            "settings" => Ok(Self::Settings),
            "cost_target" => Ok(Self::CostTarget),
            "network_copy" => Ok(Self::NetworkCopy),
            "copy_delivery" => Ok(Self::CopyDelivery),
            "delivery" => Ok(Self::Delivery),
            "creative" => Ok(Self::Creative),
            "other" => Ok(Self::Other),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for DomainPixelAuditFixKindsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tracking => write!(f, "tracking"),
            Self::Goal => write!(f, "goal"),
            Self::LandingPage => write!(f, "landing_page"),
            Self::Budget => write!(f, "budget"),
            Self::Offer => write!(f, "offer"),
            Self::Settings => write!(f, "settings"),
            Self::CostTarget => write!(f, "cost_target"),
            Self::NetworkCopy => write!(f, "network_copy"),
            Self::CopyDelivery => write!(f, "copy_delivery"),
            Self::Delivery => write!(f, "delivery"),
            Self::Creative => write!(f, "creative"),
            Self::Other => write!(f, "other"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
