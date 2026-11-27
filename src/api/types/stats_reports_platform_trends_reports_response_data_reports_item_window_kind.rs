pub use crate::prelude::*;

/// Always `range` for this report.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum PlatformTrendsReportsResponseDataReportsItemWindowKind {
    #[serde(rename = "range")]
    Range,
}
impl fmt::Display for PlatformTrendsReportsResponseDataReportsItemWindowKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Range => "range",
        };
        write!(f, "{}", s)
    }
}
