pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PartnerRevenueLinesReportsResponseDataReportsItemRowsItemIncomeSource {
    /// The income source that pays commission on this line. `null` when no source pays on it.
    #[serde(default)]
    pub id: String,
    /// Display name.
    #[serde(default)]
    pub name: String,
}

impl PartnerRevenueLinesReportsResponseDataReportsItemRowsItemIncomeSource {
    pub fn builder() -> PartnerRevenueLinesReportsResponseDataReportsItemRowsItemIncomeSourceBuilder
    {
        <PartnerRevenueLinesReportsResponseDataReportsItemRowsItemIncomeSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PartnerRevenueLinesReportsResponseDataReportsItemRowsItemIncomeSourceBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl PartnerRevenueLinesReportsResponseDataReportsItemRowsItemIncomeSourceBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PartnerRevenueLinesReportsResponseDataReportsItemRowsItemIncomeSource`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PartnerRevenueLinesReportsResponseDataReportsItemRowsItemIncomeSourceBuilder::id)
    /// - [`name`](PartnerRevenueLinesReportsResponseDataReportsItemRowsItemIncomeSourceBuilder::name)
    pub fn build(
        self,
    ) -> Result<PartnerRevenueLinesReportsResponseDataReportsItemRowsItemIncomeSource, BuildError>
    {
        Ok(
            PartnerRevenueLinesReportsResponseDataReportsItemRowsItemIncomeSource {
                id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
                name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            },
        )
    }
}
