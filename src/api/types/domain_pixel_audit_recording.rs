pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DomainPixelAuditRecording {
    /// How long the recording runs, in seconds.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub duration_seconds: f64,
    /// The ID fixes use to point at this recording.
    #[serde(default)]
    pub id: String,
    /// A link to the recording's browser events as JSON, valid for an hour.
    #[serde(default)]
    pub url: String,
}

impl DomainPixelAuditRecording {
    pub fn builder() -> DomainPixelAuditRecordingBuilder {
        <DomainPixelAuditRecordingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DomainPixelAuditRecordingBuilder {
    duration_seconds: Option<f64>,
    id: Option<String>,
    url: Option<String>,
}

impl DomainPixelAuditRecordingBuilder {
    pub fn duration_seconds(mut self, value: f64) -> Self {
        self.duration_seconds = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DomainPixelAuditRecording`].
    /// This method will fail if any of the following fields are not set:
    /// - [`duration_seconds`](DomainPixelAuditRecordingBuilder::duration_seconds)
    /// - [`id`](DomainPixelAuditRecordingBuilder::id)
    /// - [`url`](DomainPixelAuditRecordingBuilder::url)
    pub fn build(self) -> Result<DomainPixelAuditRecording, BuildError> {
        Ok(DomainPixelAuditRecording {
            duration_seconds: self
                .duration_seconds
                .ok_or_else(|| BuildError::missing_field("duration_seconds"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
        })
    }
}
