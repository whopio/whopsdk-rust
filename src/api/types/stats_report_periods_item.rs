pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct StatsReportPeriodsItem {
    #[serde(default)]
    pub period: StatsPeriod,
    /// The page of rows, by column key. A metric with no value for the row is `null`.
    #[serde(default)]
    pub rows: Vec<HashMap<String, Option<StatsReportValue>>>,
}

impl StatsReportPeriodsItem {
    pub fn builder() -> StatsReportPeriodsItemBuilder {
        <StatsReportPeriodsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StatsReportPeriodsItemBuilder {
    period: Option<StatsPeriod>,
    rows: Option<Vec<HashMap<String, Option<StatsReportValue>>>>,
}

impl StatsReportPeriodsItemBuilder {
    pub fn period(mut self, value: StatsPeriod) -> Self {
        self.period = Some(value);
        self
    }

    pub fn rows(mut self, value: Vec<HashMap<String, Option<StatsReportValue>>>) -> Self {
        self.rows = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StatsReportPeriodsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`period`](StatsReportPeriodsItemBuilder::period)
    /// - [`rows`](StatsReportPeriodsItemBuilder::rows)
    pub fn build(self) -> Result<StatsReportPeriodsItem, BuildError> {
        Ok(StatsReportPeriodsItem {
            period: self
                .period
                .ok_or_else(|| BuildError::missing_field("period"))?,
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
        })
    }
}
