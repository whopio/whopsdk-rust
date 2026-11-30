pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum PayoutFailureLimit {
    #[serde(rename = "amount")]
    #[non_exhaustive]
    Amount {
        #[serde(default)]
        amount: Money,
    },

    #[serde(rename = "count")]
    #[non_exhaustive]
    Count {
        #[serde(default)]
        count: i64,
        #[serde(default)]
        currency: String,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl PayoutFailureLimit {
    pub fn amount(amount: Money) -> Self {
        Self::Amount { amount }
    }

    pub fn count(count: i64, currency: String) -> Self {
        Self::Count { count, currency }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
