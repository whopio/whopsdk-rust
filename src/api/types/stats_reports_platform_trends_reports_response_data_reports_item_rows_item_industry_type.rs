pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryType {
    /// The value's id, such as `options_trading`.
    #[serde(default)]
    pub id: String,
    /// The value's display name.
    #[serde(default)]
    pub name: String,
}

impl PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryType {
    pub fn builder() -> PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeBuilder {
        <PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryType`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeBuilder::id)
    /// - [`name`](PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeBuilder::name)
    pub fn build(
        self,
    ) -> Result<PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryType, BuildError> {
        Ok(
            PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryType {
                id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
                name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            },
        )
    }
}
