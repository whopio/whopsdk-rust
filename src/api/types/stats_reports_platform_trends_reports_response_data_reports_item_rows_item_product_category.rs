pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PlatformTrendsReportsResponseDataReportsItemRowsItemProductCategory {
    /// The value's id, such as `options_trading`.
    #[serde(default)]
    pub id: String,
    /// The value's display name.
    #[serde(default)]
    pub name: String,
}

impl PlatformTrendsReportsResponseDataReportsItemRowsItemProductCategory {
    pub fn builder() -> PlatformTrendsReportsResponseDataReportsItemRowsItemProductCategoryBuilder {
        <PlatformTrendsReportsResponseDataReportsItemRowsItemProductCategoryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlatformTrendsReportsResponseDataReportsItemRowsItemProductCategoryBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl PlatformTrendsReportsResponseDataReportsItemRowsItemProductCategoryBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PlatformTrendsReportsResponseDataReportsItemRowsItemProductCategory`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PlatformTrendsReportsResponseDataReportsItemRowsItemProductCategoryBuilder::id)
    /// - [`name`](PlatformTrendsReportsResponseDataReportsItemRowsItemProductCategoryBuilder::name)
    pub fn build(
        self,
    ) -> Result<PlatformTrendsReportsResponseDataReportsItemRowsItemProductCategory, BuildError>
    {
        Ok(
            PlatformTrendsReportsResponseDataReportsItemRowsItemProductCategory {
                id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
                name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            },
        )
    }
}
