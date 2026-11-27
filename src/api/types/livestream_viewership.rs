pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct LivestreamViewership {
    /// Average number of viewers watching at once, not counting the host: `watch_time_seconds` divided by how long the livestream has run, rounded to one decimal place.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub average_viewers: f64,
    /// Number of members who joined the account between the start of the livestream and its end, or now while it is live. Team members are not counted.
    #[serde(default)]
    pub new_members: i64,
    /// Highest number of viewers watching at once, not counting the host.
    #[serde(default)]
    pub peak_viewers: i64,
    /// When the livestream first reached `peak_viewers`, as an ISO 8601 timestamp. `null` when nobody watched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peak_viewers_at: Option<String>,
    /// Whether viewer activity was tracked for this livestream. `false` before it starts, and after it ends when nothing was recorded, such as for livestreams from before viewer tracking existed. Every viewer count is then `0`.
    #[serde(default)]
    pub tracked: bool,
    /// Number of distinct people who watched, not counting the host. A signed-out guest counts once per visit.
    #[serde(default)]
    pub unique_viewers: i64,
    #[serde(default)]
    pub viewers: Vec<LivestreamViewersPoint>,
    /// Total time viewers spent watching, in seconds, not counting the host.
    #[serde(default)]
    pub watch_time_seconds: i64,
}

impl LivestreamViewership {
    pub fn builder() -> LivestreamViewershipBuilder {
        <LivestreamViewershipBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LivestreamViewershipBuilder {
    average_viewers: Option<f64>,
    new_members: Option<i64>,
    peak_viewers: Option<i64>,
    peak_viewers_at: Option<String>,
    tracked: Option<bool>,
    unique_viewers: Option<i64>,
    viewers: Option<Vec<LivestreamViewersPoint>>,
    watch_time_seconds: Option<i64>,
}

impl LivestreamViewershipBuilder {
    pub fn average_viewers(mut self, value: f64) -> Self {
        self.average_viewers = Some(value);
        self
    }

    pub fn new_members(mut self, value: i64) -> Self {
        self.new_members = Some(value);
        self
    }

    pub fn peak_viewers(mut self, value: i64) -> Self {
        self.peak_viewers = Some(value);
        self
    }

    pub fn peak_viewers_at(mut self, value: impl Into<String>) -> Self {
        self.peak_viewers_at = Some(value.into());
        self
    }

    pub fn tracked(mut self, value: bool) -> Self {
        self.tracked = Some(value);
        self
    }

    pub fn unique_viewers(mut self, value: i64) -> Self {
        self.unique_viewers = Some(value);
        self
    }

    pub fn viewers(mut self, value: Vec<LivestreamViewersPoint>) -> Self {
        self.viewers = Some(value);
        self
    }

    pub fn watch_time_seconds(mut self, value: i64) -> Self {
        self.watch_time_seconds = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LivestreamViewership`].
    /// This method will fail if any of the following fields are not set:
    /// - [`average_viewers`](LivestreamViewershipBuilder::average_viewers)
    /// - [`new_members`](LivestreamViewershipBuilder::new_members)
    /// - [`peak_viewers`](LivestreamViewershipBuilder::peak_viewers)
    /// - [`tracked`](LivestreamViewershipBuilder::tracked)
    /// - [`unique_viewers`](LivestreamViewershipBuilder::unique_viewers)
    /// - [`viewers`](LivestreamViewershipBuilder::viewers)
    /// - [`watch_time_seconds`](LivestreamViewershipBuilder::watch_time_seconds)
    pub fn build(self) -> Result<LivestreamViewership, BuildError> {
        Ok(LivestreamViewership {
            average_viewers: self
                .average_viewers
                .ok_or_else(|| BuildError::missing_field("average_viewers"))?,
            new_members: self
                .new_members
                .ok_or_else(|| BuildError::missing_field("new_members"))?,
            peak_viewers: self
                .peak_viewers
                .ok_or_else(|| BuildError::missing_field("peak_viewers"))?,
            peak_viewers_at: self.peak_viewers_at,
            tracked: self
                .tracked
                .ok_or_else(|| BuildError::missing_field("tracked"))?,
            unique_viewers: self
                .unique_viewers
                .ok_or_else(|| BuildError::missing_field("unique_viewers"))?,
            viewers: self
                .viewers
                .ok_or_else(|| BuildError::missing_field("viewers"))?,
            watch_time_seconds: self
                .watch_time_seconds
                .ok_or_else(|| BuildError::missing_field("watch_time_seconds"))?,
        })
    }
}
