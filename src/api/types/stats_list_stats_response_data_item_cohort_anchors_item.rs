pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ListStatsResponseDataItemCohortAnchorsItem {
    /// Value of `anchor`: the event that puts an owner in a cohort.
    #[serde(default)]
    pub anchor: String,
    /// Values of `interval` that the cohorts take.
    #[serde(default)]
    pub intervals: Vec<String>,
    /// Whether an owner can be in more than one cohort, such as each interval it is active in. When true, the values of different cohorts must not be added up.
    #[serde(default)]
    pub is_overlapping: bool,
    /// Value of `mode` that the cohorts take.
    pub mode: ListStatsResponseDataItemCohortAnchorsItemMode,
    /// Keys in `properties` that a filter must name one value of. Filtered by one of them, the cohorts start an owner at its own time in that value. For `source`, that is its first network volume from that source. Without the filter, they start an owner at its time in any value.
    #[serde(default)]
    pub one_value_properties: Vec<String>,
    /// Keys of the properties that filter the cohorts. A cohort read that filters by another property returns a 400 error. Empty when the cohorts take no filter.
    #[serde(default)]
    pub properties: Vec<String>,
}

impl ListStatsResponseDataItemCohortAnchorsItem {
    pub fn builder() -> ListStatsResponseDataItemCohortAnchorsItemBuilder {
        <ListStatsResponseDataItemCohortAnchorsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListStatsResponseDataItemCohortAnchorsItemBuilder {
    anchor: Option<String>,
    intervals: Option<Vec<String>>,
    is_overlapping: Option<bool>,
    mode: Option<ListStatsResponseDataItemCohortAnchorsItemMode>,
    one_value_properties: Option<Vec<String>>,
    properties: Option<Vec<String>>,
}

impl ListStatsResponseDataItemCohortAnchorsItemBuilder {
    pub fn anchor(mut self, value: impl Into<String>) -> Self {
        self.anchor = Some(value.into());
        self
    }

    pub fn intervals(mut self, value: Vec<String>) -> Self {
        self.intervals = Some(value);
        self
    }

    pub fn is_overlapping(mut self, value: bool) -> Self {
        self.is_overlapping = Some(value);
        self
    }

    pub fn mode(mut self, value: ListStatsResponseDataItemCohortAnchorsItemMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn one_value_properties(mut self, value: Vec<String>) -> Self {
        self.one_value_properties = Some(value);
        self
    }

    pub fn properties(mut self, value: Vec<String>) -> Self {
        self.properties = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListStatsResponseDataItemCohortAnchorsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`anchor`](ListStatsResponseDataItemCohortAnchorsItemBuilder::anchor)
    /// - [`intervals`](ListStatsResponseDataItemCohortAnchorsItemBuilder::intervals)
    /// - [`is_overlapping`](ListStatsResponseDataItemCohortAnchorsItemBuilder::is_overlapping)
    /// - [`mode`](ListStatsResponseDataItemCohortAnchorsItemBuilder::mode)
    /// - [`one_value_properties`](ListStatsResponseDataItemCohortAnchorsItemBuilder::one_value_properties)
    /// - [`properties`](ListStatsResponseDataItemCohortAnchorsItemBuilder::properties)
    pub fn build(self) -> Result<ListStatsResponseDataItemCohortAnchorsItem, BuildError> {
        Ok(ListStatsResponseDataItemCohortAnchorsItem {
            anchor: self
                .anchor
                .ok_or_else(|| BuildError::missing_field("anchor"))?,
            intervals: self
                .intervals
                .ok_or_else(|| BuildError::missing_field("intervals"))?,
            is_overlapping: self
                .is_overlapping
                .ok_or_else(|| BuildError::missing_field("is_overlapping"))?,
            mode: self.mode.ok_or_else(|| BuildError::missing_field("mode"))?,
            one_value_properties: self
                .one_value_properties
                .ok_or_else(|| BuildError::missing_field("one_value_properties"))?,
            properties: self
                .properties
                .ok_or_else(|| BuildError::missing_field("properties"))?,
        })
    }
}
