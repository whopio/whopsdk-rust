pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum PlatformTrendsReportsRequestMode {
    #[serde(rename = "public")]
    Public,
}
impl fmt::Display for PlatformTrendsReportsRequestMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Public => "public",
        };
        write!(f, "{}", s)
    }
}
