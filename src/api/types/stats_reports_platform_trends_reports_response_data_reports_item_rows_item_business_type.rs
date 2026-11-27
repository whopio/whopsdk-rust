pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessType {
    /// The value's id, such as `options_trading`.
    #[serde(default)]
    pub id: String,
    /// The value's display name.
    #[serde(default)]
    pub name: String,
}

impl PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessType {
    pub fn builder() -> PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessTypeBuilder {
        <PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessTypeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessTypeBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessTypeBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessType`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessTypeBuilder::id)
    /// - [`name`](PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessTypeBuilder::name)
    pub fn build(
        self,
    ) -> Result<PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessType, BuildError> {
        Ok(
            PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessType {
                id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
                name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            },
        )
    }
}
