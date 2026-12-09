pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ListStatsResponseDataItem {
    /// Aggregations of the metric over a period. The first is the default. Empty when the metric has one value for the full period.
    #[serde(default)]
    pub aggregations: Vec<ListStatsResponseDataItemAggregationsItem>,
    /// Cohorts that `GET /stats/{metric}/cohorts` builds from the metric. Empty when it builds none.
    #[serde(default)]
    pub cohort_anchors: Vec<ListStatsResponseDataItemCohortAnchorsItem>,
    /// Values of `window` that the metric takes. Empty when it takes none.
    #[serde(default)]
    pub cumulative_windows: Vec<String>,
    /// What the metric measures.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Intervals of a time series of the metric. Empty when the metric has no time series.
    #[serde(default)]
    pub intervals: Vec<String>,
    /// Whether a time series or report of the metric can get live updates. A read that also names a metric that is not live gets no live updates. With `breakdown_by` or the `average` aggregation, a live update reads the values again after a change.
    #[serde(default)]
    pub is_live: bool,
    /// Key of the metric. Pass it as `metric` in the path, or in `additional_metrics`.
    #[serde(default)]
    pub key: String,
    /// Params that each value of `mode` takes to name whose figures a read covers.
    #[serde(default)]
    pub mode_params: Vec<ListStatsResponseDataItemModeParamsItem>,
    /// Values of `mode` that the metric takes.
    #[serde(default)]
    pub modes: Vec<String>,
    /// Properties that filter the metric or break it down. A filter by one property with a breakdown by another can return a 400 error.
    #[serde(default)]
    pub properties: Vec<ListStatsResponseDataItemPropertiesItem>,
    /// Unit of the values of the metric.
    pub unit: ListStatsResponseDataItemUnit,
}

impl ListStatsResponseDataItem {
    pub fn builder() -> ListStatsResponseDataItemBuilder {
        <ListStatsResponseDataItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListStatsResponseDataItemBuilder {
    aggregations: Option<Vec<ListStatsResponseDataItemAggregationsItem>>,
    cohort_anchors: Option<Vec<ListStatsResponseDataItemCohortAnchorsItem>>,
    cumulative_windows: Option<Vec<String>>,
    description: Option<String>,
    intervals: Option<Vec<String>>,
    is_live: Option<bool>,
    key: Option<String>,
    mode_params: Option<Vec<ListStatsResponseDataItemModeParamsItem>>,
    modes: Option<Vec<String>>,
    properties: Option<Vec<ListStatsResponseDataItemPropertiesItem>>,
    unit: Option<ListStatsResponseDataItemUnit>,
}

impl ListStatsResponseDataItemBuilder {
    pub fn aggregations(mut self, value: Vec<ListStatsResponseDataItemAggregationsItem>) -> Self {
        self.aggregations = Some(value);
        self
    }

    pub fn cohort_anchors(
        mut self,
        value: Vec<ListStatsResponseDataItemCohortAnchorsItem>,
    ) -> Self {
        self.cohort_anchors = Some(value);
        self
    }

    pub fn cumulative_windows(mut self, value: Vec<String>) -> Self {
        self.cumulative_windows = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn intervals(mut self, value: Vec<String>) -> Self {
        self.intervals = Some(value);
        self
    }

    pub fn is_live(mut self, value: bool) -> Self {
        self.is_live = Some(value);
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn mode_params(mut self, value: Vec<ListStatsResponseDataItemModeParamsItem>) -> Self {
        self.mode_params = Some(value);
        self
    }

    pub fn modes(mut self, value: Vec<String>) -> Self {
        self.modes = Some(value);
        self
    }

    pub fn properties(mut self, value: Vec<ListStatsResponseDataItemPropertiesItem>) -> Self {
        self.properties = Some(value);
        self
    }

    pub fn unit(mut self, value: ListStatsResponseDataItemUnit) -> Self {
        self.unit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListStatsResponseDataItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`aggregations`](ListStatsResponseDataItemBuilder::aggregations)
    /// - [`cohort_anchors`](ListStatsResponseDataItemBuilder::cohort_anchors)
    /// - [`cumulative_windows`](ListStatsResponseDataItemBuilder::cumulative_windows)
    /// - [`intervals`](ListStatsResponseDataItemBuilder::intervals)
    /// - [`is_live`](ListStatsResponseDataItemBuilder::is_live)
    /// - [`key`](ListStatsResponseDataItemBuilder::key)
    /// - [`mode_params`](ListStatsResponseDataItemBuilder::mode_params)
    /// - [`modes`](ListStatsResponseDataItemBuilder::modes)
    /// - [`properties`](ListStatsResponseDataItemBuilder::properties)
    /// - [`unit`](ListStatsResponseDataItemBuilder::unit)
    pub fn build(self) -> Result<ListStatsResponseDataItem, BuildError> {
        Ok(ListStatsResponseDataItem {
            aggregations: self
                .aggregations
                .ok_or_else(|| BuildError::missing_field("aggregations"))?,
            cohort_anchors: self
                .cohort_anchors
                .ok_or_else(|| BuildError::missing_field("cohort_anchors"))?,
            cumulative_windows: self
                .cumulative_windows
                .ok_or_else(|| BuildError::missing_field("cumulative_windows"))?,
            description: self.description,
            intervals: self
                .intervals
                .ok_or_else(|| BuildError::missing_field("intervals"))?,
            is_live: self
                .is_live
                .ok_or_else(|| BuildError::missing_field("is_live"))?,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            mode_params: self
                .mode_params
                .ok_or_else(|| BuildError::missing_field("mode_params"))?,
            modes: self
                .modes
                .ok_or_else(|| BuildError::missing_field("modes"))?,
            properties: self
                .properties
                .ok_or_else(|| BuildError::missing_field("properties"))?,
            unit: self.unit.ok_or_else(|| BuildError::missing_field("unit"))?,
        })
    }
}
