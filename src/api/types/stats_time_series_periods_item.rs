pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct StatsTimeSeriesPeriodsItem {
    #[serde(default)]
    pub period: StatsPeriod,
    /// One row for each interval and value of the property. A metric with no value for the row is `null`.
    #[serde(default)]
    pub rows: Vec<StatsTimeSeriesPeriodsItemRowsItem>,
}

impl StatsTimeSeriesPeriodsItem {
    pub fn builder() -> StatsTimeSeriesPeriodsItemBuilder {
        <StatsTimeSeriesPeriodsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StatsTimeSeriesPeriodsItemBuilder {
    period: Option<StatsPeriod>,
    rows: Option<Vec<StatsTimeSeriesPeriodsItemRowsItem>>,
}

impl StatsTimeSeriesPeriodsItemBuilder {
    pub fn period(mut self, value: StatsPeriod) -> Self {
        self.period = Some(value);
        self
    }

    pub fn rows(mut self, value: Vec<StatsTimeSeriesPeriodsItemRowsItem>) -> Self {
        self.rows = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StatsTimeSeriesPeriodsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`period`](StatsTimeSeriesPeriodsItemBuilder::period)
    /// - [`rows`](StatsTimeSeriesPeriodsItemBuilder::rows)
    pub fn build(self) -> Result<StatsTimeSeriesPeriodsItem, BuildError> {
        Ok(StatsTimeSeriesPeriodsItem {
            period: self
                .period
                .ok_or_else(|| BuildError::missing_field("period"))?,
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
        })
    }
}
