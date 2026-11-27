pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum PartnerRevenueLinesReportsRequestMode {
    #[serde(rename = "owner")]
    Owner,
}
impl fmt::Display for PartnerRevenueLinesReportsRequestMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Owner => "owner",
        };
        write!(f, "{}", s)
    }
}
