pub use crate::prelude::*;

/// `awaiting_payment` until you pay for the label. `purchasing` while Whop buys the label. `purchased` once the label exists, and always for an external label. `voiding` while Whop waits for the carrier to refund a void. `voided` after a refund.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ShipmentLabelStatus {
    AwaitingPayment,
    Purchasing,
    Purchased,
    Voiding,
    Voided,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ShipmentLabelStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::AwaitingPayment => serializer.serialize_str("awaiting_payment"),
            Self::Purchasing => serializer.serialize_str("purchasing"),
            Self::Purchased => serializer.serialize_str("purchased"),
            Self::Voiding => serializer.serialize_str("voiding"),
            Self::Voided => serializer.serialize_str("voided"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ShipmentLabelStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "awaiting_payment" => Ok(Self::AwaitingPayment),
            "purchasing" => Ok(Self::Purchasing),
            "purchased" => Ok(Self::Purchased),
            "voiding" => Ok(Self::Voiding),
            "voided" => Ok(Self::Voided),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ShipmentLabelStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AwaitingPayment => write!(f, "awaiting_payment"),
            Self::Purchasing => write!(f, "purchasing"),
            Self::Purchased => write!(f, "purchased"),
            Self::Voiding => write!(f, "voiding"),
            Self::Voided => write!(f, "voided"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
