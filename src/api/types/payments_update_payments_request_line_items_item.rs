pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdatePaymentsRequestLineItemsItem {
    /// A line already on the payment to keep, prefixed `li_`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// A line to add. Each product holds one added line, so a new line for the same product replaces it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<UpdatePaymentsRequestLineItemsItemVariant>,
}

impl UpdatePaymentsRequestLineItemsItem {
    pub fn builder() -> UpdatePaymentsRequestLineItemsItemBuilder {
        <UpdatePaymentsRequestLineItemsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePaymentsRequestLineItemsItemBuilder {
    id: Option<String>,
    variant: Option<UpdatePaymentsRequestLineItemsItemVariant>,
}

impl UpdatePaymentsRequestLineItemsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn variant(mut self, value: UpdatePaymentsRequestLineItemsItemVariant) -> Self {
        self.variant = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdatePaymentsRequestLineItemsItem`].
    pub fn build(self) -> Result<UpdatePaymentsRequestLineItemsItem, BuildError> {
        Ok(UpdatePaymentsRequestLineItemsItem {
            id: self.id,
            variant: self.variant,
        })
    }
}
