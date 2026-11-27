pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LivestreamRecapChat {
    /// How many different people sent those messages.
    #[serde(default)]
    pub chatter_count: i64,
    /// Chat messages sent from a minute before `recording_started_at`, or `started_at` when the livestream was not recorded, to a minute after `ended_at`.
    #[serde(default)]
    pub message_count: i64,
    #[serde(default)]
    pub per_minute: Vec<i64>,
}

impl LivestreamRecapChat {
    pub fn builder() -> LivestreamRecapChatBuilder {
        <LivestreamRecapChatBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LivestreamRecapChatBuilder {
    chatter_count: Option<i64>,
    message_count: Option<i64>,
    per_minute: Option<Vec<i64>>,
}

impl LivestreamRecapChatBuilder {
    pub fn chatter_count(mut self, value: i64) -> Self {
        self.chatter_count = Some(value);
        self
    }

    pub fn message_count(mut self, value: i64) -> Self {
        self.message_count = Some(value);
        self
    }

    pub fn per_minute(mut self, value: Vec<i64>) -> Self {
        self.per_minute = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LivestreamRecapChat`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chatter_count`](LivestreamRecapChatBuilder::chatter_count)
    /// - [`message_count`](LivestreamRecapChatBuilder::message_count)
    /// - [`per_minute`](LivestreamRecapChatBuilder::per_minute)
    pub fn build(self) -> Result<LivestreamRecapChat, BuildError> {
        Ok(LivestreamRecapChat {
            chatter_count: self
                .chatter_count
                .ok_or_else(|| BuildError::missing_field("chatter_count"))?,
            message_count: self
                .message_count
                .ok_or_else(|| BuildError::missing_field("message_count"))?,
            per_minute: self
                .per_minute
                .ok_or_else(|| BuildError::missing_field("per_minute"))?,
        })
    }
}
