pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ListStatsResponseDataItemCohortAnchorsItem {
    /// Value of `anchor`: the event that puts an owner in a cohort.
    #[serde(default)]
    pub anchor: String,
    /// Values of `interval` that the cohorts take.
    #[serde(default)]
    pub intervals: Vec<String>,
    /// Value of `mode` that the cohorts take.
    pub mode: ListStatsResponseDataItemCohortAnchorsItemMode,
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
    mode: Option<ListStatsResponseDataItemCohortAnchorsItemMode>,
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

    pub fn mode(mut self, value: ListStatsResponseDataItemCohortAnchorsItemMode) -> Self {
        self.mode = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListStatsResponseDataItemCohortAnchorsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`anchor`](ListStatsResponseDataItemCohortAnchorsItemBuilder::anchor)
    /// - [`intervals`](ListStatsResponseDataItemCohortAnchorsItemBuilder::intervals)
    /// - [`mode`](ListStatsResponseDataItemCohortAnchorsItemBuilder::mode)
    pub fn build(self) -> Result<ListStatsResponseDataItemCohortAnchorsItem, BuildError> {
        Ok(ListStatsResponseDataItemCohortAnchorsItem {
            anchor: self
                .anchor
                .ok_or_else(|| BuildError::missing_field("anchor"))?,
            intervals: self
                .intervals
                .ok_or_else(|| BuildError::missing_field("intervals"))?,
            mode: self.mode.ok_or_else(|| BuildError::missing_field("mode"))?,
        })
    }
}
