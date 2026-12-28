pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateLivestreamsRequest {
    /// Whether viewers can send live reactions, the emoji that float over the video. Co-hosts can change it too.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live_reactions_enabled: Option<bool>,
    /// When the host plans to go live, as an ISO 8601 timestamp. Must be in the future and within one year. Only a livestream that has not started can change it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub scheduled_at: Option<DateTime<FixedOffset>>,
    /// Title members see before and during the livestream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl UpdateLivestreamsRequest {
    pub fn builder() -> UpdateLivestreamsRequestBuilder {
        <UpdateLivestreamsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateLivestreamsRequestBuilder {
    live_reactions_enabled: Option<bool>,
    scheduled_at: Option<DateTime<FixedOffset>>,
    title: Option<String>,
}

impl UpdateLivestreamsRequestBuilder {
    pub fn live_reactions_enabled(mut self, value: bool) -> Self {
        self.live_reactions_enabled = Some(value);
        self
    }

    pub fn scheduled_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.scheduled_at = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateLivestreamsRequest`].
    pub fn build(self) -> Result<UpdateLivestreamsRequest, BuildError> {
        Ok(UpdateLivestreamsRequest {
            live_reactions_enabled: self.live_reactions_enabled,
            scheduled_at: self.scheduled_at,
            title: self.title,
        })
    }
}
