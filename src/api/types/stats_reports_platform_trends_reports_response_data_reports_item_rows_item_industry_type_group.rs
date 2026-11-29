pub use crate::prelude::*;

/// Slug linking the row's `industry_type` with related industry types under other business types, such as trading courses and trading bots. Rides on `industry_type` rows.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeGroup {
    /// The value's id, such as `options_trading`.
    #[serde(default)]
    pub id: String,
    /// The value's display name.
    #[serde(default)]
    pub name: String,
}

impl PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeGroup {
    pub fn builder() -> PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeGroupBuilder
    {
        <PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeGroupBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeGroupBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeGroupBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeGroup`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeGroupBuilder::id)
    /// - [`name`](PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeGroupBuilder::name)
    pub fn build(
        self,
    ) -> Result<PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeGroup, BuildError>
    {
        Ok(
            PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeGroup {
                id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
                name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            },
        )
    }
}
