pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct InvoiceQuote {
    /// When the customer accepted and signed the quote, as an ISO 8601 timestamp. An edit to the draft clears it, unless the edit changes only `recipient_emails`. `null` when the quote was not accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accepted_at: Option<String>,
    /// How much of the quote its paid invoices in `invoice_ids` cover, before tax.
    #[serde(default)]
    pub amount_paid: Money,
    /// How much of the quote is not yet billed: its line items before tax, minus every invoice in `invoice_ids`.
    #[serde(default)]
    pub amount_remaining: Money,
    /// How much is billed as a deposit when the customer signs, before tax. `null` when the quote has no deposit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deposit_amount: Option<Money>,
    /// The share of the quote billed as a deposit when the customer signs, such as `30` for 30%. `null` when the deposit is a fixed amount or there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub deposit_percentage: Option<f64>,
    #[serde(default)]
    pub invoice_ids: Vec<String>,
    /// Where the customer pays the next unpaid invoice in `invoice_ids`. Only returned when the quote is read with its customer `token`. `null` otherwise, and when nothing is waiting to be paid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_url: Option<String>,
    /// When the draft was last emailed to its recipients as a quote, as an ISO 8601 timestamp. A quote stays a draft and cannot be paid. It is not issued on its `due_at`.
    #[serde(default)]
    pub sent_at: String,
    /// A link to the signature the customer drew, as a PNG image with a transparent background. The link expires after a short time. `null` when the quote was not accepted, and for a credential without the member:basic:read permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature_url: Option<String>,
    /// The email address of the Whop user who signed the quote. `null` when the quote was not accepted, when the signer was not signed in to Whop, and without the member:email:read permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signer_email: Option<String>,
    /// The full name the customer typed to sign the quote. `null` when the quote was not accepted, and for a credential without the member:basic:read permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signer_name: Option<String>,
}

impl InvoiceQuote {
    pub fn builder() -> InvoiceQuoteBuilder {
        <InvoiceQuoteBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoiceQuoteBuilder {
    accepted_at: Option<String>,
    amount_paid: Option<Money>,
    amount_remaining: Option<Money>,
    deposit_amount: Option<Money>,
    deposit_percentage: Option<f64>,
    invoice_ids: Option<Vec<String>>,
    payment_url: Option<String>,
    sent_at: Option<String>,
    signature_url: Option<String>,
    signer_email: Option<String>,
    signer_name: Option<String>,
}

impl InvoiceQuoteBuilder {
    pub fn accepted_at(mut self, value: impl Into<String>) -> Self {
        self.accepted_at = Some(value.into());
        self
    }

    pub fn amount_paid(mut self, value: Money) -> Self {
        self.amount_paid = Some(value);
        self
    }

    pub fn amount_remaining(mut self, value: Money) -> Self {
        self.amount_remaining = Some(value);
        self
    }

    pub fn deposit_amount(mut self, value: Money) -> Self {
        self.deposit_amount = Some(value);
        self
    }

    pub fn deposit_percentage(mut self, value: f64) -> Self {
        self.deposit_percentage = Some(value);
        self
    }

    pub fn invoice_ids(mut self, value: Vec<String>) -> Self {
        self.invoice_ids = Some(value);
        self
    }

    pub fn payment_url(mut self, value: impl Into<String>) -> Self {
        self.payment_url = Some(value.into());
        self
    }

    pub fn sent_at(mut self, value: impl Into<String>) -> Self {
        self.sent_at = Some(value.into());
        self
    }

    pub fn signature_url(mut self, value: impl Into<String>) -> Self {
        self.signature_url = Some(value.into());
        self
    }

    pub fn signer_email(mut self, value: impl Into<String>) -> Self {
        self.signer_email = Some(value.into());
        self
    }

    pub fn signer_name(mut self, value: impl Into<String>) -> Self {
        self.signer_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InvoiceQuote`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount_paid`](InvoiceQuoteBuilder::amount_paid)
    /// - [`amount_remaining`](InvoiceQuoteBuilder::amount_remaining)
    /// - [`invoice_ids`](InvoiceQuoteBuilder::invoice_ids)
    /// - [`sent_at`](InvoiceQuoteBuilder::sent_at)
    pub fn build(self) -> Result<InvoiceQuote, BuildError> {
        Ok(InvoiceQuote {
            accepted_at: self.accepted_at,
            amount_paid: self
                .amount_paid
                .ok_or_else(|| BuildError::missing_field("amount_paid"))?,
            amount_remaining: self
                .amount_remaining
                .ok_or_else(|| BuildError::missing_field("amount_remaining"))?,
            deposit_amount: self.deposit_amount,
            deposit_percentage: self.deposit_percentage,
            invoice_ids: self
                .invoice_ids
                .ok_or_else(|| BuildError::missing_field("invoice_ids"))?,
            payment_url: self.payment_url,
            sent_at: self
                .sent_at
                .ok_or_else(|| BuildError::missing_field("sent_at"))?,
            signature_url: self.signature_url,
            signer_email: self.signer_email,
            signer_name: self.signer_name,
        })
    }
}
