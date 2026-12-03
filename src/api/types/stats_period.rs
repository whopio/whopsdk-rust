pub use crate::prelude::*;

/// The period that answered, with the bounds of its data.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct StatsPeriod {
    /// Start of the period, as an ISO 8601 timestamp. `null` for `all_time`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The `period` you passed, or `previous_period` or `previous_year` for the comparison. `null` with `from` and `to`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// IANA time zone of the bounds of the period.
    #[serde(default)]
    pub time_zone: String,
    /// End of the period, as an ISO 8601 timestamp.
    #[serde(default)]
    pub to: String,
}

impl StatsPeriod {
    pub fn builder() -> StatsPeriodBuilder {
        <StatsPeriodBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StatsPeriodBuilder {
    from: Option<String>,
    key: Option<String>,
    time_zone: Option<String>,
    to: Option<String>,
}

impl StatsPeriodBuilder {
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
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

    /// Consumes the builder and constructs a [`StatsPeriod`].
    /// This method will fail if any of the following fields are not set:
    /// - [`time_zone`](StatsPeriodBuilder::time_zone)
    /// - [`to`](StatsPeriodBuilder::to)
    pub fn build(self) -> Result<StatsPeriod, BuildError> {
        Ok(StatsPeriod {
            from: self.from,
            key: self.key,
            time_zone: self
                .time_zone
                .ok_or_else(|| BuildError::missing_field("time_zone"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
        })
    }
}
