pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ListEarningsResponseDataItemResourceFour {
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    /// The trade the fee was charged on, prefixed `tint_`.
    #[serde(default)]
    pub id: String,
    pub object: ListEarningsResponseDataItemResourceFourObject,
}

impl ListEarningsResponseDataItemResourceFour {
    pub fn builder() -> ListEarningsResponseDataItemResourceFourBuilder {
        <ListEarningsResponseDataItemResourceFourBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListEarningsResponseDataItemResourceFourBuilder {
    created_at: Option<DateTime<FixedOffset>>,
    id: Option<String>,
    object: Option<ListEarningsResponseDataItemResourceFourObject>,
}

impl ListEarningsResponseDataItemResourceFourBuilder {
    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn object(mut self, value: ListEarningsResponseDataItemResourceFourObject) -> Self {
        self.object = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListEarningsResponseDataItemResourceFour`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_at`](ListEarningsResponseDataItemResourceFourBuilder::created_at)
    /// - [`id`](ListEarningsResponseDataItemResourceFourBuilder::id)
    /// - [`object`](ListEarningsResponseDataItemResourceFourBuilder::object)
    pub fn build(self) -> Result<ListEarningsResponseDataItemResourceFour, BuildError> {
        Ok(ListEarningsResponseDataItemResourceFour {
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            object: self
                .object
                .ok_or_else(|| BuildError::missing_field("object"))?,
        })
    }
}
