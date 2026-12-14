pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateQuoteShipmentsRequestLineItemsItem {
    /// The payment line item to ship, prefixed `li_`.
    #[serde(default)]
    pub line_item_id: String,
    /// How many units of the line to ship. Defaults to the line's units that are not yet in a shipment or refunded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<f64>,
}

impl CreateQuoteShipmentsRequestLineItemsItem {
    pub fn builder() -> CreateQuoteShipmentsRequestLineItemsItemBuilder {
        <CreateQuoteShipmentsRequestLineItemsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateQuoteShipmentsRequestLineItemsItemBuilder {
    line_item_id: Option<String>,
    quantity: Option<f64>,
}

impl CreateQuoteShipmentsRequestLineItemsItemBuilder {
    pub fn line_item_id(mut self, value: impl Into<String>) -> Self {
        self.line_item_id = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: f64) -> Self {
        self.quantity = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateQuoteShipmentsRequestLineItemsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`line_item_id`](CreateQuoteShipmentsRequestLineItemsItemBuilder::line_item_id)
    pub fn build(self) -> Result<CreateQuoteShipmentsRequestLineItemsItem, BuildError> {
        Ok(CreateQuoteShipmentsRequestLineItemsItem {
            line_item_id: self
                .line_item_id
                .ok_or_else(|| BuildError::missing_field("line_item_id"))?,
            quantity: self.quantity,
        })
    }
}
