pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum PartnerRevenueLinesReportsRequestBreakdownBy {
    #[serde(rename = "revenue_line")]
    RevenueLine,
}
impl fmt::Display for PartnerRevenueLinesReportsRequestBreakdownBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::RevenueLine => "revenue_line",
        };
        write!(f, "{}", s)
    }
}
