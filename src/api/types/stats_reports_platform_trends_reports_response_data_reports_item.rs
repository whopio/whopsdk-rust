pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PlatformTrendsReportsResponseDataReportsItem {
    /// The page of rows. Only the requested columns are present.
    #[serde(default)]
    pub rows: Vec<PlatformTrendsReportsResponseDataReportsItemRowsItem>,
    pub window: PlatformTrendsReportsResponseDataReportsItemWindow,
}

impl PlatformTrendsReportsResponseDataReportsItem {
    pub fn builder() -> PlatformTrendsReportsResponseDataReportsItemBuilder {
        <PlatformTrendsReportsResponseDataReportsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlatformTrendsReportsResponseDataReportsItemBuilder {
    rows: Option<Vec<PlatformTrendsReportsResponseDataReportsItemRowsItem>>,
    window: Option<PlatformTrendsReportsResponseDataReportsItemWindow>,
}

impl PlatformTrendsReportsResponseDataReportsItemBuilder {
    pub fn rows(
        mut self,
        value: Vec<PlatformTrendsReportsResponseDataReportsItemRowsItem>,
    ) -> Self {
        self.rows = Some(value);
        self
    }

    pub fn window(mut self, value: PlatformTrendsReportsResponseDataReportsItemWindow) -> Self {
        self.window = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PlatformTrendsReportsResponseDataReportsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rows`](PlatformTrendsReportsResponseDataReportsItemBuilder::rows)
    /// - [`window`](PlatformTrendsReportsResponseDataReportsItemBuilder::window)
    pub fn build(self) -> Result<PlatformTrendsReportsResponseDataReportsItem, BuildError> {
        Ok(PlatformTrendsReportsResponseDataReportsItem {
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
            window: self
                .window
                .ok_or_else(|| BuildError::missing_field("window"))?,
        })
    }
}
