pub use crate::prelude::*;

/// The quote's deposit. Only with `send_as` set to `quote`. Left out or `null`, a quote sent again keeps its deposit.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SendInvoicesRequestQuote {
    /// A fixed amount in the invoice's currency to bill as a deposit when the customer signs, such as `200` for $200.00. It must be less than the quote total. Mutually exclusive with `deposit_percentage`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deposit_amount: Option<f64>,
    /// The share of the quote to bill as a deposit when the customer signs, such as `30` for 30%. The customer is then taken to pay it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deposit_percentage: Option<f64>,
}

impl SendInvoicesRequestQuote {
    pub fn builder() -> SendInvoicesRequestQuoteBuilder {
        <SendInvoicesRequestQuoteBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SendInvoicesRequestQuoteBuilder {
    deposit_amount: Option<f64>,
    deposit_percentage: Option<f64>,
}

impl SendInvoicesRequestQuoteBuilder {
    pub fn deposit_amount(mut self, value: f64) -> Self {
        self.deposit_amount = Some(value);
        self
    }

    pub fn deposit_percentage(mut self, value: f64) -> Self {
        self.deposit_percentage = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SendInvoicesRequestQuote`].
    pub fn build(self) -> Result<SendInvoicesRequestQuote, BuildError> {
        Ok(SendInvoicesRequestQuote {
            deposit_amount: self.deposit_amount,
            deposit_percentage: self.deposit_percentage,
        })
    }
}
