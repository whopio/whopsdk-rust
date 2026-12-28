pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Livestream {
    /// ID of the bounty submission this livestream records proof for. `null` for a regular livestream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bounty_submission_id: Option<String>,
    /// When the livestream was created, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// When the livestream ended, as an ISO 8601 timestamp. `null` while it is live or before it starts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<String>,
    /// ID of the livestreams experience the livestream is in, prefixed `exp_`. `null` when the experience no longer exists.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experience_id: Option<String>,
    /// User who hosts the livestream. `null` when the host account no longer exists.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<UserSummary>,
    /// Livestream ID, prefixed `lfeed_`.
    #[serde(default)]
    pub id: String,
    /// Whether viewers can send live reactions, the emoji that float over the video.
    #[serde(default)]
    pub live_reactions_enabled: bool,
    /// When members can start waiting for a scheduled livestream and the host can start it, as an ISO 8601 timestamp. `null` when the livestream was not scheduled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opens_at: Option<String>,
    /// When the recording was pinned or last moved, as an ISO 8601 timestamp. Pinned livestreams are ordered by it, newest first. `null` when not pinned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned_at: Option<String>,
    /// Top moments AI picked from chat, and chat activity. Only `retrieve` returns it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recap: Option<LivestreamRecap>,
    /// When the recording's first frame was captured, as an ISO 8601 timestamp. Offsets into the recording count from here, not from `started_at`. `null` until recording starts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recording_started_at: Option<String>,
    /// State of the recording. `null` when the livestream was not recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recording_status: Option<LivestreamRecordingStatus>,
    /// A temporary link to the recording's video file. Retrieve the livestream again for a fresh link. `null` until the recording is ready, when it was deleted, or when it is still processing three hours after the livestream ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recording_url: Option<String>,
    /// When the host plans to go live, as an ISO 8601 timestamp. `null` when the livestream was not scheduled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_at: Option<String>,
    /// When the livestream went live, as an ISO 8601 timestamp. `null` before it starts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    /// Where the livestream is in its lifecycle. `scheduled` until the host goes live, `live` while it streams, and `ended` after. A scheduled livestream that does not start within an hour of `scheduled_at` is deleted.
    pub status: LivestreamStatus,
    /// A temporary link to a still frame from the livestream. `null` when none was captured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// Display title of the livestream. `Untitled Livestream` when the host did not set one.
    #[serde(default)]
    pub title: String,
}

impl Livestream {
    pub fn builder() -> LivestreamBuilder {
        <LivestreamBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LivestreamBuilder {
    bounty_submission_id: Option<String>,
    created_at: Option<String>,
    ended_at: Option<String>,
    experience_id: Option<String>,
    host: Option<UserSummary>,
    id: Option<String>,
    live_reactions_enabled: Option<bool>,
    opens_at: Option<String>,
    pinned_at: Option<String>,
    recap: Option<LivestreamRecap>,
    recording_started_at: Option<String>,
    recording_status: Option<LivestreamRecordingStatus>,
    recording_url: Option<String>,
    scheduled_at: Option<String>,
    started_at: Option<String>,
    status: Option<LivestreamStatus>,
    thumbnail_url: Option<String>,
    title: Option<String>,
}

impl LivestreamBuilder {
    pub fn bounty_submission_id(mut self, value: impl Into<String>) -> Self {
        self.bounty_submission_id = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn ended_at(mut self, value: impl Into<String>) -> Self {
        self.ended_at = Some(value.into());
        self
    }

    pub fn experience_id(mut self, value: impl Into<String>) -> Self {
        self.experience_id = Some(value.into());
        self
    }

    pub fn host(mut self, value: UserSummary) -> Self {
        self.host = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn live_reactions_enabled(mut self, value: bool) -> Self {
        self.live_reactions_enabled = Some(value);
        self
    }

    pub fn opens_at(mut self, value: impl Into<String>) -> Self {
        self.opens_at = Some(value.into());
        self
    }

    pub fn pinned_at(mut self, value: impl Into<String>) -> Self {
        self.pinned_at = Some(value.into());
        self
    }

    pub fn recap(mut self, value: LivestreamRecap) -> Self {
        self.recap = Some(value);
        self
    }

    pub fn recording_started_at(mut self, value: impl Into<String>) -> Self {
        self.recording_started_at = Some(value.into());
        self
    }

    pub fn recording_status(mut self, value: LivestreamRecordingStatus) -> Self {
        self.recording_status = Some(value);
        self
    }

    pub fn recording_url(mut self, value: impl Into<String>) -> Self {
        self.recording_url = Some(value.into());
        self
    }

    pub fn scheduled_at(mut self, value: impl Into<String>) -> Self {
        self.scheduled_at = Some(value.into());
        self
    }

    pub fn started_at(mut self, value: impl Into<String>) -> Self {
        self.started_at = Some(value.into());
        self
    }

    pub fn status(mut self, value: LivestreamStatus) -> Self {
        self.status = Some(value);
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

    /// Consumes the builder and constructs a [`Livestream`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_at`](LivestreamBuilder::created_at)
    /// - [`id`](LivestreamBuilder::id)
    /// - [`live_reactions_enabled`](LivestreamBuilder::live_reactions_enabled)
    /// - [`status`](LivestreamBuilder::status)
    /// - [`title`](LivestreamBuilder::title)
    pub fn build(self) -> Result<Livestream, BuildError> {
        Ok(Livestream {
            bounty_submission_id: self.bounty_submission_id,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            ended_at: self.ended_at,
            experience_id: self.experience_id,
            host: self.host,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            live_reactions_enabled: self
                .live_reactions_enabled
                .ok_or_else(|| BuildError::missing_field("live_reactions_enabled"))?,
            opens_at: self.opens_at,
            pinned_at: self.pinned_at,
            recap: self.recap,
            recording_started_at: self.recording_started_at,
            recording_status: self.recording_status,
            recording_url: self.recording_url,
            scheduled_at: self.scheduled_at,
            started_at: self.started_at,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            thumbnail_url: self.thumbnail_url,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
        })
    }
}
