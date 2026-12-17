pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateInvoicesRequestItemsItem {
    /// Text shown under a custom charge on the invoice, its email, and its PDF, up to 1,000 characters. Line breaks are kept. Only for an item with `variant`, where it is saved as that variant's `description` and overrides `variant.description`. An item with `variant_id` shows its variant's own description and rejects this field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// An amount taken off this item, in its currency. It can't be more than the item comes to. The invoice's own `discount_amount` is then shared over what the items have left. It applies to this invoice only, never to renewals. Omitted, `null` or `0` means none. Sending `items` again replaces every item's discount. Setting or raising one requires plan:create. So does keeping one while items are added or removed, on an item that now comes to less, or while the first charge moves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Find or create a variant inline by its attributes, using the payment API properties. Requires plan:create.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<UpdateInvoicesRequestItemsItemVariant>,
    /// An existing variant belonging to the account, identified by its plan_ ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant_id: Option<String>,
}

impl UpdateInvoicesRequestItemsItem {
    pub fn builder() -> UpdateInvoicesRequestItemsItemBuilder {
        <UpdateInvoicesRequestItemsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateInvoicesRequestItemsItemBuilder {
    description: Option<String>,
    discount_amount: Option<f64>,
    quantity: Option<i64>,
    variant: Option<UpdateInvoicesRequestItemsItemVariant>,
    variant_id: Option<String>,
}

impl UpdateInvoicesRequestItemsItemBuilder {
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn discount_amount(mut self, value: f64) -> Self {
        self.discount_amount = Some(value);
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn variant(mut self, value: UpdateInvoicesRequestItemsItemVariant) -> Self {
        self.variant = Some(value);
        self
    }

    pub fn variant_id(mut self, value: impl Into<String>) -> Self {
        self.variant_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateInvoicesRequestItemsItem`].
    pub fn build(self) -> Result<UpdateInvoicesRequestItemsItem, BuildError> {
        Ok(UpdateInvoicesRequestItemsItem {
            description: self.description,
            discount_amount: self.discount_amount,
            quantity: self.quantity,
            variant: self.variant,
            variant_id: self.variant_id,
        })
    }
}
