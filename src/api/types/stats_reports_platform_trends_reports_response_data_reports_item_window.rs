pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PlatformTrendsReportsResponseDataReportsItemWindow {
    /// Always `null` for a range window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Start of the data that answered the window, as an ISO 8601 timestamp. `null` for `all_time`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The window as requested, such as `30d` or `prev:7d`.
    #[serde(default)]
    pub key: String,
    /// Always `range` for this report.
    pub kind: PlatformTrendsReportsResponseDataReportsItemWindowKind,
    /// The zone the window's boundaries fall in.
    #[serde(default)]
    pub time_zone: String,
    /// End of the data that answered the window, exclusive, as an ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

impl PlatformTrendsReportsResponseDataReportsItemWindow {
    pub fn builder() -> PlatformTrendsReportsResponseDataReportsItemWindowBuilder {
        <PlatformTrendsReportsResponseDataReportsItemWindowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlatformTrendsReportsResponseDataReportsItemWindowBuilder {
    as_of: Option<String>,
    from: Option<String>,
    key: Option<String>,
    kind: Option<PlatformTrendsReportsResponseDataReportsItemWindowKind>,
    time_zone: Option<String>,
    to: Option<String>,
}

impl PlatformTrendsReportsResponseDataReportsItemWindowBuilder {
    pub fn as_of(mut self, value: impl Into<String>) -> Self {
        self.as_of = Some(value.into());
        self
    }

    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn kind(mut self, value: PlatformTrendsReportsResponseDataReportsItemWindowKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn time_zone(mut self, value: impl Into<String>) -> Self {
        self.time_zone = Some(value.into());
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PlatformTrendsReportsResponseDataReportsItemWindow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](PlatformTrendsReportsResponseDataReportsItemWindowBuilder::key)
    /// - [`kind`](PlatformTrendsReportsResponseDataReportsItemWindowBuilder::kind)
    /// - [`time_zone`](PlatformTrendsReportsResponseDataReportsItemWindowBuilder::time_zone)
    pub fn build(self) -> Result<PlatformTrendsReportsResponseDataReportsItemWindow, BuildError> {
        Ok(PlatformTrendsReportsResponseDataReportsItemWindow {
            as_of: self.as_of,
            from: self.from,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            time_zone: self
                .time_zone
                .ok_or_else(|| BuildError::missing_field("time_zone"))?,
            to: self.to,
        })
    }
}
