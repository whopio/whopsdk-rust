pub use crate::prelude::*;

/// Required when `type` is `card_present`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreatePaymentsRequestPaymentMethodCardPresent {
    /// The platform the reader runs on. Tap to Pay is offered in different countries on each platform, so Whop checks the account against the named one, as the card_present session does.
    pub platform: CreatePaymentsRequestPaymentMethodCardPresentPlatform,
    /// The reader that collects the payment. Use `tap_to_pay` for the phone or tablet itself. Use `bluetooth_reader` for a card reader paired over Bluetooth. Use `smart_reader` for an internet-connected reader paired with a code. Omit it when the point of sale doesn't know.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reader: Option<CreatePaymentsRequestPaymentMethodCardPresentReader>,
    /// Whether Whop emails the receipt to the buyer without a request from the seller. Defaults to true. Whop finds the buyer by their card or by a claim of the sale. Pass false when the point of sale asks the buyer how to get their receipt. Whop still emails a buyer that `POST /payments/{id}/attach_buyer` names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_receipt_email: Option<bool>,
}

impl CreatePaymentsRequestPaymentMethodCardPresent {
    pub fn builder() -> CreatePaymentsRequestPaymentMethodCardPresentBuilder {
        <CreatePaymentsRequestPaymentMethodCardPresentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreatePaymentsRequestPaymentMethodCardPresentBuilder {
    platform: Option<CreatePaymentsRequestPaymentMethodCardPresentPlatform>,
    reader: Option<CreatePaymentsRequestPaymentMethodCardPresentReader>,
    send_receipt_email: Option<bool>,
}

impl CreatePaymentsRequestPaymentMethodCardPresentBuilder {
    pub fn platform(
        mut self,
        value: CreatePaymentsRequestPaymentMethodCardPresentPlatform,
    ) -> Self {
        self.platform = Some(value);
        self
    }

    pub fn reader(mut self, value: CreatePaymentsRequestPaymentMethodCardPresentReader) -> Self {
        self.reader = Some(value);
        self
    }

    pub fn send_receipt_email(mut self, value: bool) -> Self {
        self.send_receipt_email = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreatePaymentsRequestPaymentMethodCardPresent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`platform`](CreatePaymentsRequestPaymentMethodCardPresentBuilder::platform)
    pub fn build(self) -> Result<CreatePaymentsRequestPaymentMethodCardPresent, BuildError> {
        Ok(CreatePaymentsRequestPaymentMethodCardPresent {
            platform: self
                .platform
                .ok_or_else(|| BuildError::missing_field("platform"))?,
            reader: self.reader,
            send_receipt_email: self.send_receipt_email,
        })
    }
}
