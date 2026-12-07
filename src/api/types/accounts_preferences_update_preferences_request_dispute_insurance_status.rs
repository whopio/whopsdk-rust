pub use crate::prelude::*;

/// Set it to `training` to enroll the account in dispute insurance and accept the dispute insurance fee on each payment. Whop then sends the account's card payments to an insurer for fraud review. Any other value is rejected. Not available to all accounts yet. Whop describes the business to the insurer from what it already knows about it. Requires the `payment:dispute` scope on your API key.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum UpdatePreferencesRequestDisputeInsuranceStatus {
    #[serde(rename = "training")]
    Training,
}
impl fmt::Display for UpdatePreferencesRequestDisputeInsuranceStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Training => "training",
        };
        write!(f, "{}", s)
    }
}
