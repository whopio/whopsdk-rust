pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct StatsReport {
    /// Property that each row is a value of, or `null` for one row for each period.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breakdown_by: Option<String>,
    /// The breakdown first, then each requested metric, in row order.
    #[serde(default)]
    pub columns: Vec<StatsColumn>,
    /// When the data was read, as an ISO 8601 timestamp.
    #[serde(default)]
    pub data_as_of: String,
    /// The period you asked for, then the period it is compared with. Rows have the same order in each period.
    #[serde(default)]
    pub periods: Vec<StatsReportPeriodsItem>,
}

impl StatsReport {
    pub fn builder() -> StatsReportBuilder {
        <StatsReportBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StatsReportBuilder {
    breakdown_by: Option<String>,
    columns: Option<Vec<StatsColumn>>,
    data_as_of: Option<String>,
    periods: Option<Vec<StatsReportPeriodsItem>>,
}

impl StatsReportBuilder {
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

    pub fn periods(mut self, value: Vec<StatsReportPeriodsItem>) -> Self {
        self.periods = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StatsReport`].
    /// This method will fail if any of the following fields are not set:
    /// - [`columns`](StatsReportBuilder::columns)
    /// - [`data_as_of`](StatsReportBuilder::data_as_of)
    /// - [`periods`](StatsReportBuilder::periods)
    pub fn build(self) -> Result<StatsReport, BuildError> {
        Ok(StatsReport {
            breakdown_by: self.breakdown_by,
            columns: self
                .columns
                .ok_or_else(|| BuildError::missing_field("columns"))?,
            data_as_of: self
                .data_as_of
                .ok_or_else(|| BuildError::missing_field("data_as_of"))?,
            periods: self
                .periods
                .ok_or_else(|| BuildError::missing_field("periods"))?,
        })
    }
}
