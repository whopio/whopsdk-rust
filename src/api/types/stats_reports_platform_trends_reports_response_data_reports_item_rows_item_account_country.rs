pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PlatformTrendsReportsResponseDataReportsItemRowsItemAccountCountry {
    /// The value's id, such as `options_trading`.
    #[serde(default)]
    pub id: String,
    /// The value's display name.
    #[serde(default)]
    pub name: String,
}

impl PlatformTrendsReportsResponseDataReportsItemRowsItemAccountCountry {
    pub fn builder() -> PlatformTrendsReportsResponseDataReportsItemRowsItemAccountCountryBuilder {
        <PlatformTrendsReportsResponseDataReportsItemRowsItemAccountCountryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlatformTrendsReportsResponseDataReportsItemRowsItemAccountCountryBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl PlatformTrendsReportsResponseDataReportsItemRowsItemAccountCountryBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PlatformTrendsReportsResponseDataReportsItemRowsItemAccountCountry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PlatformTrendsReportsResponseDataReportsItemRowsItemAccountCountryBuilder::id)
    /// - [`name`](PlatformTrendsReportsResponseDataReportsItemRowsItemAccountCountryBuilder::name)
    pub fn build(
        self,
    ) -> Result<PlatformTrendsReportsResponseDataReportsItemRowsItemAccountCountry, BuildError>
    {
        Ok(
            PlatformTrendsReportsResponseDataReportsItemRowsItemAccountCountry {
                id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
                name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            },
        )
    }
}
