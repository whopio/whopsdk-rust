pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PartnerRevenueLinesReportsResponseData {
    /// What each row is, or `null` for one total row per window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breakdown_by: Option<String>,
    /// The breakdown first, then each requested column, in row order.
    #[serde(default)]
    pub columns: Vec<HashMap<String, serde_json::Value>>,
    /// When the data was read, as an ISO 8601 timestamp.
    #[serde(default)]
    pub data_as_of: String,
    /// The report's key.
    #[serde(default)]
    pub report: String,
    /// One entry per requested window, in request order. Rows line up by index across entries.
    #[serde(default)]
    pub reports: Vec<PartnerRevenueLinesReportsResponseDataReportsItem>,
}

impl PartnerRevenueLinesReportsResponseData {
    pub fn builder() -> PartnerRevenueLinesReportsResponseDataBuilder {
        <PartnerRevenueLinesReportsResponseDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PartnerRevenueLinesReportsResponseDataBuilder {
    breakdown_by: Option<String>,
    columns: Option<Vec<HashMap<String, serde_json::Value>>>,
    data_as_of: Option<String>,
    report: Option<String>,
    reports: Option<Vec<PartnerRevenueLinesReportsResponseDataReportsItem>>,
}

impl PartnerRevenueLinesReportsResponseDataBuilder {
    pub fn breakdown_by(mut self, value: impl Into<String>) -> Self {
        self.breakdown_by = Some(value.into());
        self
    }

    pub fn columns(mut self, value: Vec<HashMap<String, serde_json::Value>>) -> Self {
        self.columns = Some(value);
        self
    }

    pub fn data_as_of(mut self, value: impl Into<String>) -> Self {
        self.data_as_of = Some(value.into());
        self
    }

    pub fn report(mut self, value: impl Into<String>) -> Self {
        self.report = Some(value.into());
        self
    }

    pub fn reports(
        mut self,
        value: Vec<PartnerRevenueLinesReportsResponseDataReportsItem>,
    ) -> Self {
        self.reports = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PartnerRevenueLinesReportsResponseData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`columns`](PartnerRevenueLinesReportsResponseDataBuilder::columns)
    /// - [`data_as_of`](PartnerRevenueLinesReportsResponseDataBuilder::data_as_of)
    /// - [`report`](PartnerRevenueLinesReportsResponseDataBuilder::report)
    /// - [`reports`](PartnerRevenueLinesReportsResponseDataBuilder::reports)
    pub fn build(self) -> Result<PartnerRevenueLinesReportsResponseData, BuildError> {
        Ok(PartnerRevenueLinesReportsResponseData {
            breakdown_by: self.breakdown_by,
            columns: self
                .columns
                .ok_or_else(|| BuildError::missing_field("columns"))?,
            data_as_of: self
                .data_as_of
                .ok_or_else(|| BuildError::missing_field("data_as_of"))?,
            report: self
                .report
                .ok_or_else(|| BuildError::missing_field("report"))?,
            reports: self
                .reports
                .ok_or_else(|| BuildError::missing_field("reports"))?,
        })
    }
}
