pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct DeclineAdsRequest {
    /// What to change in the ad. The user who added the ad sees this note.
    #[serde(default)]
    pub note: String,
    /// Why you decline the ad.
    pub reason: DeclineAdsRequestReason,
}

impl DeclineAdsRequest {
    pub fn builder() -> DeclineAdsRequestBuilder {
        <DeclineAdsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeclineAdsRequestBuilder {
    note: Option<String>,
    reason: Option<DeclineAdsRequestReason>,
}

impl DeclineAdsRequestBuilder {
    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }

    pub fn reason(mut self, value: DeclineAdsRequestReason) -> Self {
        self.reason = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeclineAdsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`note`](DeclineAdsRequestBuilder::note)
    /// - [`reason`](DeclineAdsRequestBuilder::reason)
    pub fn build(self) -> Result<DeclineAdsRequest, BuildError> {
        Ok(DeclineAdsRequest {
            note: self.note.ok_or_else(|| BuildError::missing_field("note"))?,
            reason: self
                .reason
                .ok_or_else(|| BuildError::missing_field("reason"))?,
        })
    }
}
