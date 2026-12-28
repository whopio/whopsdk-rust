pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateLivestreamsRequest {
    /// ID of the livestreams experience to go live or schedule the livestream in, prefixed `exp_`.
    #[serde(default)]
    pub experience_id: String,
    /// When `true`, members get a notification that the livestream is live. Defaults to `true`. Only for going live now, so you cannot send it with `scheduled_at`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_members: Option<bool>,
    /// When the host plans to go live, as an ISO 8601 timestamp. Must be in the future and within one year. Leave it out to go live now.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub scheduled_at: Option<DateTime<FixedOffset>>,
    /// Title members see before and during the livestream.
    #[serde(default)]
    pub title: String,
}

impl CreateLivestreamsRequest {
    pub fn builder() -> CreateLivestreamsRequestBuilder {
        <CreateLivestreamsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateLivestreamsRequestBuilder {
    experience_id: Option<String>,
    notify_members: Option<bool>,
    scheduled_at: Option<DateTime<FixedOffset>>,
    title: Option<String>,
}

impl CreateLivestreamsRequestBuilder {
    pub fn experience_id(mut self, value: impl Into<String>) -> Self {
        self.experience_id = Some(value.into());
        self
    }

    pub fn notify_members(mut self, value: bool) -> Self {
        self.notify_members = Some(value);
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

    /// Consumes the builder and constructs a [`CreateLivestreamsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`experience_id`](CreateLivestreamsRequestBuilder::experience_id)
    /// - [`title`](CreateLivestreamsRequestBuilder::title)
    pub fn build(self) -> Result<CreateLivestreamsRequest, BuildError> {
        Ok(CreateLivestreamsRequest {
            experience_id: self
                .experience_id
                .ok_or_else(|| BuildError::missing_field("experience_id"))?,
            notify_members: self.notify_members,
            scheduled_at: self.scheduled_at,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
        })
    }
}
