pub use crate::prelude::*;

/// Prices the purchase as an in-person sale. Send `{ "type": "card_present" }` to quote what a `card_present` payment charges: tax is calculated at the account's business address, and `discount` and `line_items[].discount` are taken off before tax. A `card_present` payment then charges the quote with `quote_id`. An in-person quote takes no `address`, `shipping_address`, `tax_ids`, `ip_address`, `presentment_currency` or `presentment_country`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreatePaymentQuotesRequestPaymentMethod {
    /// The kind of payment the quote prices.
    pub r#type: CreatePaymentQuotesRequestPaymentMethodType,
}

impl CreatePaymentQuotesRequestPaymentMethod {
    pub fn builder() -> CreatePaymentQuotesRequestPaymentMethodBuilder {
        <CreatePaymentQuotesRequestPaymentMethodBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreatePaymentQuotesRequestPaymentMethodBuilder {
    r#type: Option<CreatePaymentQuotesRequestPaymentMethodType>,
}

impl CreatePaymentQuotesRequestPaymentMethodBuilder {
    pub fn r#type(mut self, value: CreatePaymentQuotesRequestPaymentMethodType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreatePaymentQuotesRequestPaymentMethod`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](CreatePaymentQuotesRequestPaymentMethodBuilder::r#type)
    pub fn build(self) -> Result<CreatePaymentQuotesRequestPaymentMethod, BuildError> {
        Ok(CreatePaymentQuotesRequestPaymentMethod {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
