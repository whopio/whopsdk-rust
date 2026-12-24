pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct LivestreamRecap {
    /// Chat activity during the livestream. Only callers with the `livestream:moderate` permission get it. `null` for other callers, while `status` is `pending`, before the livestream ends, or when the recap could not be started.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat: Option<LivestreamRecapChat>,
    #[serde(default)]
    pub moments: Vec<LivestreamRecapMoment>,
    /// `pending` while the recap is being generated and `ready` once it is. `unavailable` when the livestream has not ended, had no chat, or the recap could not be started. Retrieve the livestream again later while it is `pending`, or to retry a recap that could not be started.
    pub status: LivestreamRecapStatus,
}

impl LivestreamRecap {
    pub fn builder() -> LivestreamRecapBuilder {
        <LivestreamRecapBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LivestreamRecapBuilder {
    chat: Option<LivestreamRecapChat>,
    moments: Option<Vec<LivestreamRecapMoment>>,
    status: Option<LivestreamRecapStatus>,
}

impl LivestreamRecapBuilder {
    pub fn chat(mut self, value: LivestreamRecapChat) -> Self {
        self.chat = Some(value);
        self
    }

    pub fn moments(mut self, value: Vec<LivestreamRecapMoment>) -> Self {
        self.moments = Some(value);
        self
    }

    pub fn status(mut self, value: LivestreamRecapStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LivestreamRecap`].
    /// This method will fail if any of the following fields are not set:
    /// - [`moments`](LivestreamRecapBuilder::moments)
    /// - [`status`](LivestreamRecapBuilder::status)
    pub fn build(self) -> Result<LivestreamRecap, BuildError> {
        Ok(LivestreamRecap {
            chat: self.chat,
            moments: self
                .moments
                .ok_or_else(|| BuildError::missing_field("moments"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
