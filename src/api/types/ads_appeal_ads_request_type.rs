pub use crate::prelude::*;

/// How to review the ad again. `website` reviews it against its website as it is now.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AppealAdsRequestType {
    #[serde(rename = "website")]
    Website,
}
impl fmt::Display for AppealAdsRequestType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Website => "website",
        };
        write!(f, "{}", s)
    }
}
