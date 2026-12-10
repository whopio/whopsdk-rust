pub use crate::prelude::*;

/// The event.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MemberLastActivityEventEventName {
    PaymentCompleted,
    PaymentDisputed,
    PaymentResolutionCreated,
    PixelCheckoutStarted,
    PixelCustom,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for MemberLastActivityEventEventName {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::PaymentCompleted => serializer.serialize_str("payment.completed"),
            Self::PaymentDisputed => serializer.serialize_str("payment.disputed"),
            Self::PaymentResolutionCreated => {
                serializer.serialize_str("payment.resolution.created")
            }
            Self::PixelCheckoutStarted => serializer.serialize_str("pixel.checkout_started"),
            Self::PixelCustom => serializer.serialize_str("pixel.custom"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for MemberLastActivityEventEventName {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "payment.completed" => Ok(Self::PaymentCompleted),
            "payment.disputed" => Ok(Self::PaymentDisputed),
            "payment.resolution.created" => Ok(Self::PaymentResolutionCreated),
            "pixel.checkout_started" => Ok(Self::PixelCheckoutStarted),
            "pixel.custom" => Ok(Self::PixelCustom),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for MemberLastActivityEventEventName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PaymentCompleted => write!(f, "payment.completed"),
            Self::PaymentDisputed => write!(f, "payment.disputed"),
            Self::PaymentResolutionCreated => write!(f, "payment.resolution.created"),
            Self::PixelCheckoutStarted => write!(f, "pixel.checkout_started"),
            Self::PixelCustom => write!(f, "pixel.custom"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
