pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PlatformTrendsReportsResponseDataReportsItemRowsItemProductsPerBusinessBand {
    /// The value's id, such as `options_trading`.
    #[serde(default)]
    pub id: String,
    /// The value's display name.
    #[serde(default)]
    pub name: String,
}

impl PlatformTrendsReportsResponseDataReportsItemRowsItemProductsPerBusinessBand {
    pub fn builder(
    ) -> PlatformTrendsReportsResponseDataReportsItemRowsItemProductsPerBusinessBandBuilder {
        <PlatformTrendsReportsResponseDataReportsItemRowsItemProductsPerBusinessBandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlatformTrendsReportsResponseDataReportsItemRowsItemProductsPerBusinessBandBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl PlatformTrendsReportsResponseDataReportsItemRowsItemProductsPerBusinessBandBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PlatformTrendsReportsResponseDataReportsItemRowsItemProductsPerBusinessBand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PlatformTrendsReportsResponseDataReportsItemRowsItemProductsPerBusinessBandBuilder::id)
    /// - [`name`](PlatformTrendsReportsResponseDataReportsItemRowsItemProductsPerBusinessBandBuilder::name)
    pub fn build(
        self,
    ) -> Result<
        PlatformTrendsReportsResponseDataReportsItemRowsItemProductsPerBusinessBand,
        BuildError,
    > {
        Ok(
            PlatformTrendsReportsResponseDataReportsItemRowsItemProductsPerBusinessBand {
                id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
                name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            },
        )
    }
}
