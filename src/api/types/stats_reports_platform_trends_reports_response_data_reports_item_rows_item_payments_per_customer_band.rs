pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PlatformTrendsReportsResponseDataReportsItemRowsItemPaymentsPerCustomerBand {
    /// The value's id, such as `options_trading`.
    #[serde(default)]
    pub id: String,
    /// The value's display name.
    #[serde(default)]
    pub name: String,
}

impl PlatformTrendsReportsResponseDataReportsItemRowsItemPaymentsPerCustomerBand {
    pub fn builder(
    ) -> PlatformTrendsReportsResponseDataReportsItemRowsItemPaymentsPerCustomerBandBuilder {
        <PlatformTrendsReportsResponseDataReportsItemRowsItemPaymentsPerCustomerBandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlatformTrendsReportsResponseDataReportsItemRowsItemPaymentsPerCustomerBandBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl PlatformTrendsReportsResponseDataReportsItemRowsItemPaymentsPerCustomerBandBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PlatformTrendsReportsResponseDataReportsItemRowsItemPaymentsPerCustomerBand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PlatformTrendsReportsResponseDataReportsItemRowsItemPaymentsPerCustomerBandBuilder::id)
    /// - [`name`](PlatformTrendsReportsResponseDataReportsItemRowsItemPaymentsPerCustomerBandBuilder::name)
    pub fn build(
        self,
    ) -> Result<
        PlatformTrendsReportsResponseDataReportsItemRowsItemPaymentsPerCustomerBand,
        BuildError,
    > {
        Ok(
            PlatformTrendsReportsResponseDataReportsItemRowsItemPaymentsPerCustomerBand {
                id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
                name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            },
        )
    }
}
