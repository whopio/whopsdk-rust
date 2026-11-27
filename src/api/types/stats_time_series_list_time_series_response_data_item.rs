pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ListTimeSeriesResponseDataItem {
    /// Supported breakdown_by values when they differ from the filter properties.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breakdowns: Option<Vec<String>>,
    /// A short description of what the metric measures.
    #[serde(default)]
    pub description: String,
    /// The metric's key. Pass it to GET /stats/time_series/{metric} to query its values.
    #[serde(default)]
    pub key: String,
    /// The values of the mode parameter that the metric takes. owner reads the account or user named. global reads all of Whop.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modes: Option<Vec<String>>,
    /// Human-readable display name for the metric.
    #[serde(default)]
    pub name: String,
    /// The properties you can use with this metric — pass one as a filter (property=value) to narrow the series, or as breakdown_by=property to split it.
    #[serde(default)]
    pub properties: Vec<String>,
    /// How to read the metric's values: count is an integer, currency is a decimal amount, and percent is a number where 1.6 means 1.6%.
    pub unit: ListTimeSeriesResponseDataItemUnit,
    /// Snapshot metrics only: the trailing windows you can pass as snapshot_window, for example 30d. Absent on live metrics, which use from/to instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub windows: Option<Vec<String>>,
}

impl ListTimeSeriesResponseDataItem {
    pub fn builder() -> ListTimeSeriesResponseDataItemBuilder {
        <ListTimeSeriesResponseDataItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListTimeSeriesResponseDataItemBuilder {
    breakdowns: Option<Vec<String>>,
    description: Option<String>,
    key: Option<String>,
    modes: Option<Vec<String>>,
    name: Option<String>,
    properties: Option<Vec<String>>,
    unit: Option<ListTimeSeriesResponseDataItemUnit>,
    windows: Option<Vec<String>>,
}

impl ListTimeSeriesResponseDataItemBuilder {
    pub fn breakdowns(mut self, value: Vec<String>) -> Self {
        self.breakdowns = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn modes(mut self, value: Vec<String>) -> Self {
        self.modes = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn properties(mut self, value: Vec<String>) -> Self {
        self.properties = Some(value);
        self
    }

    pub fn unit(mut self, value: ListTimeSeriesResponseDataItemUnit) -> Self {
        self.unit = Some(value);
        self
    }

    pub fn windows(mut self, value: Vec<String>) -> Self {
        self.windows = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListTimeSeriesResponseDataItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`description`](ListTimeSeriesResponseDataItemBuilder::description)
    /// - [`key`](ListTimeSeriesResponseDataItemBuilder::key)
    /// - [`name`](ListTimeSeriesResponseDataItemBuilder::name)
    /// - [`properties`](ListTimeSeriesResponseDataItemBuilder::properties)
    /// - [`unit`](ListTimeSeriesResponseDataItemBuilder::unit)
    pub fn build(self) -> Result<ListTimeSeriesResponseDataItem, BuildError> {
        Ok(ListTimeSeriesResponseDataItem {
            breakdowns: self.breakdowns,
            description: self
                .description
                .ok_or_else(|| BuildError::missing_field("description"))?,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            modes: self.modes,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            properties: self
                .properties
                .ok_or_else(|| BuildError::missing_field("properties"))?,
            unit: self.unit.ok_or_else(|| BuildError::missing_field("unit"))?,
            windows: self.windows,
        })
    }
}
