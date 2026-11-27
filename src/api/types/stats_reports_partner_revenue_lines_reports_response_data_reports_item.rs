pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PartnerRevenueLinesReportsResponseDataReportsItem {
    /// The page of rows. Only the requested columns are present.
    #[serde(default)]
    pub rows: Vec<PartnerRevenueLinesReportsResponseDataReportsItemRowsItem>,
    /// The window that answered, with the bounds of its data.
    #[serde(default)]
    pub window: HashMap<String, serde_json::Value>,
}

impl PartnerRevenueLinesReportsResponseDataReportsItem {
    pub fn builder() -> PartnerRevenueLinesReportsResponseDataReportsItemBuilder {
        <PartnerRevenueLinesReportsResponseDataReportsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PartnerRevenueLinesReportsResponseDataReportsItemBuilder {
    rows: Option<Vec<PartnerRevenueLinesReportsResponseDataReportsItemRowsItem>>,
    window: Option<HashMap<String, serde_json::Value>>,
}

impl PartnerRevenueLinesReportsResponseDataReportsItemBuilder {
    pub fn rows(
        mut self,
        value: Vec<PartnerRevenueLinesReportsResponseDataReportsItemRowsItem>,
    ) -> Self {
        self.rows = Some(value);
        self
    }

    pub fn window(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.window = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PartnerRevenueLinesReportsResponseDataReportsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rows`](PartnerRevenueLinesReportsResponseDataReportsItemBuilder::rows)
    /// - [`window`](PartnerRevenueLinesReportsResponseDataReportsItemBuilder::window)
    pub fn build(self) -> Result<PartnerRevenueLinesReportsResponseDataReportsItem, BuildError> {
        Ok(PartnerRevenueLinesReportsResponseDataReportsItem {
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
            window: self
                .window
                .ok_or_else(|| BuildError::missing_field("window"))?,
        })
    }
}
