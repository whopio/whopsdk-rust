pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct StatsTimeSeries {
    /// Property that splits each interval, or `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breakdown_by: Option<String>,
    /// The breakdown first, then each requested metric, in row order.
    #[serde(default)]
    pub columns: Vec<StatsColumn>,
    /// When the data was read, as an ISO 8601 timestamp.
    #[serde(default)]
    pub data_as_of: String,
    /// Length of each row of the series.
    #[serde(default)]
    pub interval: String,
    /// The period you asked for, then the period it is compared with. Rows have the same order in each period.
    #[serde(default)]
    pub periods: Vec<StatsTimeSeriesPeriodsItem>,
}

impl StatsTimeSeries {
    pub fn builder() -> StatsTimeSeriesBuilder {
        <StatsTimeSeriesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StatsTimeSeriesBuilder {
    breakdown_by: Option<String>,
    columns: Option<Vec<StatsColumn>>,
    data_as_of: Option<String>,
    interval: Option<String>,
    periods: Option<Vec<StatsTimeSeriesPeriodsItem>>,
}

impl StatsTimeSeriesBuilder {
    pub fn breakdown_by(mut self, value: impl Into<String>) -> Self {
        self.breakdown_by = Some(value.into());
        self
    }

    pub fn columns(mut self, value: Vec<StatsColumn>) -> Self {
        self.columns = Some(value);
        self
    }

    pub fn data_as_of(mut self, value: impl Into<String>) -> Self {
        self.data_as_of = Some(value.into());
        self
    }

    pub fn interval(mut self, value: impl Into<String>) -> Self {
        self.interval = Some(value.into());
        self
    }

    pub fn periods(mut self, value: Vec<StatsTimeSeriesPeriodsItem>) -> Self {
        self.periods = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StatsTimeSeries`].
    /// This method will fail if any of the following fields are not set:
    /// - [`columns`](StatsTimeSeriesBuilder::columns)
    /// - [`data_as_of`](StatsTimeSeriesBuilder::data_as_of)
    /// - [`interval`](StatsTimeSeriesBuilder::interval)
    /// - [`periods`](StatsTimeSeriesBuilder::periods)
    pub fn build(self) -> Result<StatsTimeSeries, BuildError> {
        Ok(StatsTimeSeries {
            breakdown_by: self.breakdown_by,
            columns: self
                .columns
                .ok_or_else(|| BuildError::missing_field("columns"))?,
            data_as_of: self
                .data_as_of
                .ok_or_else(|| BuildError::missing_field("data_as_of"))?,
            interval: self
                .interval
                .ok_or_else(|| BuildError::missing_field("interval"))?,
            periods: self
                .periods
                .ok_or_else(|| BuildError::missing_field("periods"))?,
        })
    }
}
