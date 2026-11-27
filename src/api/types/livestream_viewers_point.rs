pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LivestreamViewersPoint {
    /// Seconds from the start of the livestream to the start of this minute.
    #[serde(default)]
    pub offset_seconds: i64,
    /// Highest number of viewers watching at once during this minute, not counting the host.
    #[serde(default)]
    pub viewers: i64,
}

impl LivestreamViewersPoint {
    pub fn builder() -> LivestreamViewersPointBuilder {
        <LivestreamViewersPointBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LivestreamViewersPointBuilder {
    offset_seconds: Option<i64>,
    viewers: Option<i64>,
}

impl LivestreamViewersPointBuilder {
    pub fn offset_seconds(mut self, value: i64) -> Self {
        self.offset_seconds = Some(value);
        self
    }

    pub fn viewers(mut self, value: i64) -> Self {
        self.viewers = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LivestreamViewersPoint`].
    /// This method will fail if any of the following fields are not set:
    /// - [`offset_seconds`](LivestreamViewersPointBuilder::offset_seconds)
    /// - [`viewers`](LivestreamViewersPointBuilder::viewers)
    pub fn build(self) -> Result<LivestreamViewersPoint, BuildError> {
        Ok(LivestreamViewersPoint {
            offset_seconds: self
                .offset_seconds
                .ok_or_else(|| BuildError::missing_field("offset_seconds"))?,
            viewers: self
                .viewers
                .ok_or_else(|| BuildError::missing_field("viewers"))?,
        })
    }
}
