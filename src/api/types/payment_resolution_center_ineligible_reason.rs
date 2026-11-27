pub use crate::prelude::*;

/// Why the buyer cannot open a Resolution Center case on this payment with `POST /resolution_center_cases`, or null when they can. `already_opened`: a case is already open or was decided (a withdrawn case does not count). `unsupported_payment_processor`: the payment method does not support cases. `out_of_date`: the window to open a case has passed. `not_paid`: the payment is not `paid`. `free`: nothing was charged. `already_refunded`: some of it has been refunded.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PaymentResolutionCenterIneligibleReason {
    AlreadyOpened,
    UnsupportedPaymentProcessor,
    OutOfDate,
    NotPaid,
    Free,
    AlreadyRefunded,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PaymentResolutionCenterIneligibleReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::AlreadyOpened => serializer.serialize_str("already_opened"),
            Self::UnsupportedPaymentProcessor => {
                serializer.serialize_str("unsupported_payment_processor")
            }
            Self::OutOfDate => serializer.serialize_str("out_of_date"),
            Self::NotPaid => serializer.serialize_str("not_paid"),
            Self::Free => serializer.serialize_str("free"),
            Self::AlreadyRefunded => serializer.serialize_str("already_refunded"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PaymentResolutionCenterIneligibleReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "already_opened" => Ok(Self::AlreadyOpened),
            "unsupported_payment_processor" => Ok(Self::UnsupportedPaymentProcessor),
            "out_of_date" => Ok(Self::OutOfDate),
            "not_paid" => Ok(Self::NotPaid),
            "free" => Ok(Self::Free),
            "already_refunded" => Ok(Self::AlreadyRefunded),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PaymentResolutionCenterIneligibleReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyOpened => write!(f, "already_opened"),
            Self::UnsupportedPaymentProcessor => write!(f, "unsupported_payment_processor"),
            Self::OutOfDate => write!(f, "out_of_date"),
            Self::NotPaid => write!(f, "not_paid"),
            Self::Free => write!(f, "free"),
            Self::AlreadyRefunded => write!(f, "already_refunded"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
