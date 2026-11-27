pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SendInvoicesRequest {
    /// When to charge the draft's `payment_method_id`, as an ISO 8601 timestamp in the future and no earlier than `send_at`. Only for a draft with a `payment_method_id` and a total above zero. Omit to charge on `due_at` if it is still ahead when the draft is sent, or right away otherwise. A scheduled send that runs after `charge_at` charges right away.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charge_at: Option<DateTime<FixedOffset>>,
    /// How the subscription this invoice starts collects each renewal. `charge_automatically` charges the payment method that paid the invoice each period: the draft's `payment_method_id`, or the one the customer pays the invoice link with. `send_invoice` issues a numbered invoice each period, due on the renewal date and emailed with its payment link to the latest invoice's `recipient_emails`, so it needs at least one recipient and isn't available for invoices billed to a business. Defaults to `charge_automatically`. Only for a draft with a recurring item. A scheduled send applies it when it fires (see `scheduled_collection_method`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collection_method: Option<SendInvoicesRequestCollectionMethod>,
    /// A note to the customer in the quote email. It is not stored. Only with `send_as` set to `quote`. Defaults to "Please review and accept this quote" when it is blank or left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// A fixed amount in the invoice's currency to bill as a deposit when the customer signs, such as `200` for $200.00. It must be less than the quote total. Mutually exclusive with `quote_deposit_percentage`. Only with `send_as` set to `quote`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_deposit_amount: Option<f64>,
    /// The share of the quote to bill as a deposit when the customer signs, such as `30` for 30%. The customer is then taken to pay it. Only with `send_as` set to `quote`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_deposit_percentage: Option<f64>,
    /// How to send the draft. `invoice` issues it and emails it to be paid. `quote` emails it as a quote and keeps it a draft. Defaults to `invoice`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_as: Option<SendInvoicesRequestSendAs>,
    /// When to send the draft, as an ISO 8601 timestamp in the future. Omit to send now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_at: Option<DateTime<FixedOffset>>,
}

impl SendInvoicesRequest {
    pub fn builder() -> SendInvoicesRequestBuilder {
        <SendInvoicesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SendInvoicesRequestBuilder {
    charge_at: Option<DateTime<FixedOffset>>,
    collection_method: Option<SendInvoicesRequestCollectionMethod>,
    message: Option<String>,
    quote_deposit_amount: Option<f64>,
    quote_deposit_percentage: Option<f64>,
    send_as: Option<SendInvoicesRequestSendAs>,
    send_at: Option<DateTime<FixedOffset>>,
}

impl SendInvoicesRequestBuilder {
    pub fn charge_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.charge_at = Some(value);
        self
    }

    pub fn collection_method(mut self, value: SendInvoicesRequestCollectionMethod) -> Self {
        self.collection_method = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn quote_deposit_amount(mut self, value: f64) -> Self {
        self.quote_deposit_amount = Some(value);
        self
    }

    pub fn quote_deposit_percentage(mut self, value: f64) -> Self {
        self.quote_deposit_percentage = Some(value);
        self
    }

    pub fn send_as(mut self, value: SendInvoicesRequestSendAs) -> Self {
        self.send_as = Some(value);
        self
    }

    pub fn send_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.send_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SendInvoicesRequest`].
    pub fn build(self) -> Result<SendInvoicesRequest, BuildError> {
        Ok(SendInvoicesRequest {
            charge_at: self.charge_at,
            collection_method: self.collection_method,
            message: self.message,
            quote_deposit_amount: self.quote_deposit_amount,
            quote_deposit_percentage: self.quote_deposit_percentage,
            send_as: self.send_as,
            send_at: self.send_at,
        })
    }
}
