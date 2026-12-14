pub use crate::prelude::*;

/// The two-letter country code. Only `US` is supported.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ShipmentLabelAddressCountry {
    #[serde(rename = "US")]
    Us,
}
impl fmt::Display for ShipmentLabelAddressCountry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Us => "US",
        };
        write!(f, "{}", s)
    }
}
