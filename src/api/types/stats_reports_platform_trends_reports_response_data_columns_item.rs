pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PlatformTrendsReportsResponseDataColumnsItem {
    /// Metrics only. How to combine the metric across rows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregate: Option<PlatformTrendsReportsResponseDataColumnsItemAggregate>,
    /// The column's key on each row.
    #[serde(default)]
    pub key: String,
    /// The column's display name.
    #[serde(default)]
    pub name: String,
    /// An attribute of the row, or a number measured over it.
    pub r#type: PlatformTrendsReportsResponseDataColumnsItemType,
    /// Metrics only. Sets the value's JSON type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<PlatformTrendsReportsResponseDataColumnsItemUnit>,
    /// Metrics only. The column an `average` metric is weighted by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<String>,
}

impl PlatformTrendsReportsResponseDataColumnsItem {
    pub fn builder() -> PlatformTrendsReportsResponseDataColumnsItemBuilder {
        <PlatformTrendsReportsResponseDataColumnsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlatformTrendsReportsResponseDataColumnsItemBuilder {
    aggregate: Option<PlatformTrendsReportsResponseDataColumnsItemAggregate>,
    key: Option<String>,
    name: Option<String>,
    r#type: Option<PlatformTrendsReportsResponseDataColumnsItemType>,
    unit: Option<PlatformTrendsReportsResponseDataColumnsItemUnit>,
    weight: Option<String>,
}

impl PlatformTrendsReportsResponseDataColumnsItemBuilder {
    pub fn aggregate(
        mut self,
        value: PlatformTrendsReportsResponseDataColumnsItemAggregate,
    ) -> Self {
        self.aggregate = Some(value);
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: PlatformTrendsReportsResponseDataColumnsItemType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn unit(mut self, value: PlatformTrendsReportsResponseDataColumnsItemUnit) -> Self {
        self.unit = Some(value);
        self
    }

    pub fn weight(mut self, value: impl Into<String>) -> Self {
        self.weight = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PlatformTrendsReportsResponseDataColumnsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](PlatformTrendsReportsResponseDataColumnsItemBuilder::key)
    /// - [`name`](PlatformTrendsReportsResponseDataColumnsItemBuilder::name)
    /// - [`r#type`](PlatformTrendsReportsResponseDataColumnsItemBuilder::r#type)
    pub fn build(self) -> Result<PlatformTrendsReportsResponseDataColumnsItem, BuildError> {
        Ok(PlatformTrendsReportsResponseDataColumnsItem {
            aggregate: self.aggregate,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            unit: self.unit,
            weight: self.weight,
        })
    }
}
