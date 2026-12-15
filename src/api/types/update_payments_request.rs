pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdatePaymentsRequest {
    /// The payment's line items. Send every line already on the payment back by `id`. On a paid payment that isn't `card_present`, `variant_id` moves a line to another variant of the same product. The payment must have a `shipping_address`. Lines can change only in the 30 minutes after the membership's first paid payment, or after this payment when it has no membership. The new variant must be one-time. It must have the same `initial_price`, `currency`, `application_fee_amount`, `tax_type` and `expiration_days` as the line's variant. When the payment has a promo code, the promo code must apply to both variants or to neither of them. The line keeps the amounts it was charged. The new variant gives up stock for the line's quantity, and the old variant gets that stock back. The membership's items move to the new variant too. A paid payment can't add or remove lines. A paid payment with a refund, a dispute or a shipment can't change its lines. A `card_present` payment taken in the US in USD adds lines with `variant` after the card is read. On an open payment, update within 30 seconds of the card read, before the reader confirms it. On a `capture: false` payment, update before you capture it for the new `total`. Added lines can be kept by `id`, added with `variant`, or removed by leaving them out. Added lines aren't taxed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_items: Option<Vec<UpdatePaymentsRequestLineItemsItem>>,
    /// Changes to the payment's own key-value data, merged key by key: a value sets the key and null removes it. Keys left out are unchanged. At most 50 keys, with keys up to 100 characters and text values up to 500. Keys Whop manages are refused.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, Option<UpdatePaymentsRequestMetadataValue>>>,
    /// Where the buyer continues after completing an off-site step. An absolute https URL without credentials, at most 2,048 characters. Only for payments created with a `confirmation_token`, and only until the buyer has returned. Omit it to leave it unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_url: Option<String>,
    /// The complete new shipping address. It replaces the current address as a whole and is never merged with it. Send every field the address should have, including the ones that are not changing. Any field you leave out is cleared: sending only `city` leaves an address with nothing but a city. Pass null to remove the address, or omit `shipping_address` to leave it unchanged. It cannot change once a shipment exists for the payment. It can change only in the 30 minutes after the membership's first paid payment, or after this payment when it has no membership.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_address: Option<UpdatePaymentsRequestShippingAddress>,
}

impl UpdatePaymentsRequest {
    pub fn builder() -> UpdatePaymentsRequestBuilder {
        <UpdatePaymentsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePaymentsRequestBuilder {
    line_items: Option<Vec<UpdatePaymentsRequestLineItemsItem>>,
    metadata: Option<HashMap<String, Option<UpdatePaymentsRequestMetadataValue>>>,
    return_url: Option<String>,
    shipping_address: Option<UpdatePaymentsRequestShippingAddress>,
}

impl UpdatePaymentsRequestBuilder {
    pub fn line_items(mut self, value: Vec<UpdatePaymentsRequestLineItemsItem>) -> Self {
        self.line_items = Some(value);
        self
    }

    pub fn metadata(
        mut self,
        value: HashMap<String, Option<UpdatePaymentsRequestMetadataValue>>,
    ) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn return_url(mut self, value: impl Into<String>) -> Self {
        self.return_url = Some(value.into());
        self
    }

    pub fn shipping_address(mut self, value: UpdatePaymentsRequestShippingAddress) -> Self {
        self.shipping_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdatePaymentsRequest`].
    pub fn build(self) -> Result<UpdatePaymentsRequest, BuildError> {
        Ok(UpdatePaymentsRequest {
            line_items: self.line_items,
            metadata: self.metadata,
            return_url: self.return_url,
            shipping_address: self.shipping_address,
        })
    }
}
