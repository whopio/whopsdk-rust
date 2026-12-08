pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ListEarningsResponseDataItemResourceIncomeSource {
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    /// The referred partner business's own commission the share was paid on, prefixed `afpy_`.
    #[serde(default)]
    pub id: String,
    /// Which income source that commission is on.
    pub income_source: ListEarningsResponseDataItemResourceIncomeSourceIncomeSource,
    pub object: ListEarningsResponseDataItemResourceIncomeSourceObject,
}

impl ListEarningsResponseDataItemResourceIncomeSource {
    pub fn builder() -> ListEarningsResponseDataItemResourceIncomeSourceBuilder {
        <ListEarningsResponseDataItemResourceIncomeSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListEarningsResponseDataItemResourceIncomeSourceBuilder {
    created_at: Option<DateTime<FixedOffset>>,
    id: Option<String>,
    income_source: Option<ListEarningsResponseDataItemResourceIncomeSourceIncomeSource>,
    object: Option<ListEarningsResponseDataItemResourceIncomeSourceObject>,
}

impl ListEarningsResponseDataItemResourceIncomeSourceBuilder {
    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn income_source(
        mut self,
        value: ListEarningsResponseDataItemResourceIncomeSourceIncomeSource,
    ) -> Self {
        self.income_source = Some(value);
        self
    }

    pub fn object(mut self, value: ListEarningsResponseDataItemResourceIncomeSourceObject) -> Self {
        self.object = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListEarningsResponseDataItemResourceIncomeSource`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_at`](ListEarningsResponseDataItemResourceIncomeSourceBuilder::created_at)
    /// - [`id`](ListEarningsResponseDataItemResourceIncomeSourceBuilder::id)
    /// - [`income_source`](ListEarningsResponseDataItemResourceIncomeSourceBuilder::income_source)
    /// - [`object`](ListEarningsResponseDataItemResourceIncomeSourceBuilder::object)
    pub fn build(self) -> Result<ListEarningsResponseDataItemResourceIncomeSource, BuildError> {
        Ok(ListEarningsResponseDataItemResourceIncomeSource {
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            income_source: self
                .income_source
                .ok_or_else(|| BuildError::missing_field("income_source"))?,
            object: self
                .object
                .ok_or_else(|| BuildError::missing_field("object"))?,
        })
    }
}
