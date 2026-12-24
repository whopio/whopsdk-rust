pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LivestreamRecapMoment {
    /// One sentence on what happened and how chat reacted, in at most 140 characters.
    #[serde(default)]
    pub description: String,
    /// Where chat's reaction to the moment ends, in seconds from the same point as `offset_seconds`. Never before `offset_seconds`, and never after the next moment's `offset_seconds`.
    #[serde(default)]
    pub end_offset_seconds: i64,
    /// Chat message that best sums up the moment.
    #[serde(default)]
    pub message: LivestreamRecapMessage,
    /// Where the moment starts, shortly before chat reacted, in seconds from `recording_started_at`, or from `started_at` when the livestream was not recorded.
    #[serde(default)]
    pub offset_seconds: i64,
    /// A temporary link to an image from the livestream, captured near the moment. Retrieve the livestream again for a fresh link. `null` when no image was saved, or when the recording was deleted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// What happened on stream, in at most 60 characters.
    #[serde(default)]
    pub title: String,
}

impl LivestreamRecapMoment {
    pub fn builder() -> LivestreamRecapMomentBuilder {
        <LivestreamRecapMomentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LivestreamRecapMomentBuilder {
    description: Option<String>,
    end_offset_seconds: Option<i64>,
    message: Option<LivestreamRecapMessage>,
    offset_seconds: Option<i64>,
    thumbnail_url: Option<String>,
    title: Option<String>,
}

impl LivestreamRecapMomentBuilder {
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn end_offset_seconds(mut self, value: i64) -> Self {
        self.end_offset_seconds = Some(value);
        self
    }

    pub fn message(mut self, value: LivestreamRecapMessage) -> Self {
        self.message = Some(value);
        self
    }

    pub fn offset_seconds(mut self, value: i64) -> Self {
        self.offset_seconds = Some(value);
        self
    }

    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`LivestreamRecapMoment`].
    /// This method will fail if any of the following fields are not set:
    /// - [`description`](LivestreamRecapMomentBuilder::description)
    /// - [`end_offset_seconds`](LivestreamRecapMomentBuilder::end_offset_seconds)
    /// - [`message`](LivestreamRecapMomentBuilder::message)
    /// - [`offset_seconds`](LivestreamRecapMomentBuilder::offset_seconds)
    /// - [`title`](LivestreamRecapMomentBuilder::title)
    pub fn build(self) -> Result<LivestreamRecapMoment, BuildError> {
        Ok(LivestreamRecapMoment {
            description: self
                .description
                .ok_or_else(|| BuildError::missing_field("description"))?,
            end_offset_seconds: self
                .end_offset_seconds
                .ok_or_else(|| BuildError::missing_field("end_offset_seconds"))?,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
            offset_seconds: self
                .offset_seconds
                .ok_or_else(|| BuildError::missing_field("offset_seconds"))?,
            thumbnail_url: self.thumbnail_url,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
        })
    }
}
