pub use crate::prelude::*;

/// A line to add. Each product holds one added line, so a new line for the same product replaces it.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdatePaymentsRequestLineItemsItemVariant {
    /// Price in the payment's currency, up to two decimal places. `0` removes the product's added line.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub initial_price: f64,
    /// Product for the line, matched by `external_identifier`. Created hidden if it doesn't exist. An existing product must be hidden.
    #[serde(default)]
    pub product: UpdatePaymentsRequestLineItemsItemVariantProduct,
}

impl UpdatePaymentsRequestLineItemsItemVariant {
    pub fn builder() -> UpdatePaymentsRequestLineItemsItemVariantBuilder {
        <UpdatePaymentsRequestLineItemsItemVariantBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePaymentsRequestLineItemsItemVariantBuilder {
    initial_price: Option<f64>,
    product: Option<UpdatePaymentsRequestLineItemsItemVariantProduct>,
}

impl UpdatePaymentsRequestLineItemsItemVariantBuilder {
    pub fn initial_price(mut self, value: f64) -> Self {
        self.initial_price = Some(value);
        self
    }

    pub fn product(mut self, value: UpdatePaymentsRequestLineItemsItemVariantProduct) -> Self {
        self.product = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdatePaymentsRequestLineItemsItemVariant`].
    /// This method will fail if any of the following fields are not set:
    /// - [`initial_price`](UpdatePaymentsRequestLineItemsItemVariantBuilder::initial_price)
    /// - [`product`](UpdatePaymentsRequestLineItemsItemVariantBuilder::product)
    pub fn build(self) -> Result<UpdatePaymentsRequestLineItemsItemVariant, BuildError> {
        Ok(UpdatePaymentsRequestLineItemsItemVariant {
            initial_price: self
                .initial_price
                .ok_or_else(|| BuildError::missing_field("initial_price"))?,
            product: self
                .product
                .ok_or_else(|| BuildError::missing_field("product"))?,
        })
    }
}
