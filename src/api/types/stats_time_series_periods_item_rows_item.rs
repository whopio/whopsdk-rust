pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct StatsTimeSeriesPeriodsItemRowsItem {
    /// Start of the interval, as an ISO 8601 timestamp in UTC.
    #[serde(default)]
    pub interval_start: String,
}

impl StatsTimeSeriesPeriodsItemRowsItem {
    pub fn builder() -> StatsTimeSeriesPeriodsItemRowsItemBuilder {
        <StatsTimeSeriesPeriodsItemRowsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StatsTimeSeriesPeriodsItemRowsItemBuilder {
    interval_start: Option<String>,
}

impl StatsTimeSeriesPeriodsItemRowsItemBuilder {
    pub fn interval_start(mut self, value: impl Into<String>) -> Self {
        self.interval_start = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`StatsTimeSeriesPeriodsItemRowsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`interval_start`](StatsTimeSeriesPeriodsItemRowsItemBuilder::interval_start)
    pub fn build(self) -> Result<StatsTimeSeriesPeriodsItemRowsItem, BuildError> {
        Ok(StatsTimeSeriesPeriodsItemRowsItem {
            interval_start: self
                .interval_start
                .ok_or_else(|| BuildError::missing_field("interval_start"))?,
        })
    }
}
