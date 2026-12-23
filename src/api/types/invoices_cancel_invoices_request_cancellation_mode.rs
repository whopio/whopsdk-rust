pub use crate::prelude::*;

/// How to cancel the invoice: `void`, `uncollectible`, or `close`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CancelInvoicesRequestCancellationMode {
    Void,
    Uncollectible,
    Close,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CancelInvoicesRequestCancellationMode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Void => serializer.serialize_str("void"),
            Self::Uncollectible => serializer.serialize_str("uncollectible"),
            Self::Close => serializer.serialize_str("close"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CancelInvoicesRequestCancellationMode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "void" => Ok(Self::Void),
            "uncollectible" => Ok(Self::Uncollectible),
            "close" => Ok(Self::Close),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CancelInvoicesRequestCancellationMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Void => write!(f, "void"),
            Self::Uncollectible => write!(f, "uncollectible"),
            Self::Close => write!(f, "close"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
