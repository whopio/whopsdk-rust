pub use crate::prelude::*;

/// How to send the draft. `invoice` issues it and emails it to be paid. `quote` emails it as a quote and keeps it a draft. Defaults to `invoice`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SendInvoicesRequestSendAs {
    Invoice,
    Quote,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SendInvoicesRequestSendAs {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Invoice => serializer.serialize_str("invoice"),
            Self::Quote => serializer.serialize_str("quote"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SendInvoicesRequestSendAs {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "invoice" => Ok(Self::Invoice),
            "quote" => Ok(Self::Quote),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SendInvoicesRequestSendAs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invoice => write!(f, "invoice"),
            Self::Quote => write!(f, "quote"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
