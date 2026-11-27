pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PartnerRevenueLinesReportsResponseDataReportsItemRowsItemRevenueLine {
    /// The ledger category of the revenue line.
    #[serde(default)]
    pub id: String,
    /// Display name.
    #[serde(default)]
    pub name: String,
}

impl PartnerRevenueLinesReportsResponseDataReportsItemRowsItemRevenueLine {
    pub fn builder() -> PartnerRevenueLinesReportsResponseDataReportsItemRowsItemRevenueLineBuilder
    {
        <PartnerRevenueLinesReportsResponseDataReportsItemRowsItemRevenueLineBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PartnerRevenueLinesReportsResponseDataReportsItemRowsItemRevenueLineBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl PartnerRevenueLinesReportsResponseDataReportsItemRowsItemRevenueLineBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PartnerRevenueLinesReportsResponseDataReportsItemRowsItemRevenueLine`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PartnerRevenueLinesReportsResponseDataReportsItemRowsItemRevenueLineBuilder::id)
    /// - [`name`](PartnerRevenueLinesReportsResponseDataReportsItemRowsItemRevenueLineBuilder::name)
    pub fn build(
        self,
    ) -> Result<PartnerRevenueLinesReportsResponseDataReportsItemRowsItemRevenueLine, BuildError>
    {
        Ok(
            PartnerRevenueLinesReportsResponseDataReportsItemRowsItemRevenueLine {
                id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
                name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            },
        )
    }
}
