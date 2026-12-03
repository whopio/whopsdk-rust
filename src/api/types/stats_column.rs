pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct StatsColumn {
    /// Report metrics only. How the metric became one value over each period. `null` when the metric has one value for the full period.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregation: Option<StatsColumnAggregation>,
    /// Key of the column, as rows carry it.
    #[serde(default)]
    pub key: String,
    /// `property` when the column is what the row is. `metric` when it is a value measured over the row.
    pub r#type: StatsColumnType,
    /// Metrics only. A `currency` value is a Money object. Other values are numbers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<StatsColumnUnit>,
}

impl StatsColumn {
    pub fn builder() -> StatsColumnBuilder {
        <StatsColumnBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StatsColumnBuilder {
    aggregation: Option<StatsColumnAggregation>,
    key: Option<String>,
    r#type: Option<StatsColumnType>,
    unit: Option<StatsColumnUnit>,
}

impl StatsColumnBuilder {
    pub fn aggregation(mut self, value: StatsColumnAggregation) -> Self {
        self.aggregation = Some(value);
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: StatsColumnType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn unit(mut self, value: StatsColumnUnit) -> Self {
        self.unit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StatsColumn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](StatsColumnBuilder::key)
    /// - [`r#type`](StatsColumnBuilder::r#type)
    pub fn build(self) -> Result<StatsColumn, BuildError> {
        Ok(StatsColumn {
            aggregation: self.aggregation,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            unit: self.unit,
        })
    }
}
