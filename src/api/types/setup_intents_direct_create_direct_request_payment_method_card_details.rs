pub use crate::prelude::*;

/// The card's raw fields. Sent to the vault host and tokenized before it reaches Whop; Whop's servers never receive the number.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateDirectRequestPaymentMethodCardDetails2 {
    /// The card security code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cvc: Option<String>,
    /// The expiry month.
    #[serde(default)]
    pub exp_month: i64,
    /// The four-digit expiry year.
    #[serde(default)]
    pub exp_year: i64,
    /// The card number, digits only.
    #[serde(default)]
    pub number: String,
}

impl CreateDirectRequestPaymentMethodCardDetails2 {
    pub fn builder() -> CreateDirectRequestPaymentMethodCardDetails2Builder {
        <CreateDirectRequestPaymentMethodCardDetails2Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateDirectRequestPaymentMethodCardDetails2Builder {
    cvc: Option<String>,
    exp_month: Option<i64>,
    exp_year: Option<i64>,
    number: Option<String>,
}

impl CreateDirectRequestPaymentMethodCardDetails2Builder {
    pub fn cvc(mut self, value: impl Into<String>) -> Self {
        self.cvc = Some(value.into());
        self
    }

    pub fn exp_month(mut self, value: i64) -> Self {
        self.exp_month = Some(value);
        self
    }

    pub fn exp_year(mut self, value: i64) -> Self {
        self.exp_year = Some(value);
        self
    }

    pub fn number(mut self, value: impl Into<String>) -> Self {
        self.number = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateDirectRequestPaymentMethodCardDetails2`].
    /// This method will fail if any of the following fields are not set:
    /// - [`exp_month`](CreateDirectRequestPaymentMethodCardDetails2Builder::exp_month)
    /// - [`exp_year`](CreateDirectRequestPaymentMethodCardDetails2Builder::exp_year)
    /// - [`number`](CreateDirectRequestPaymentMethodCardDetails2Builder::number)
    pub fn build(self) -> Result<CreateDirectRequestPaymentMethodCardDetails2, BuildError> {
        Ok(CreateDirectRequestPaymentMethodCardDetails2 {
            cvc: self.cvc,
            exp_month: self
                .exp_month
                .ok_or_else(|| BuildError::missing_field("exp_month"))?,
            exp_year: self
                .exp_year
                .ok_or_else(|| BuildError::missing_field("exp_year"))?,
            number: self
                .number
                .ok_or_else(|| BuildError::missing_field("number"))?,
        })
    }
}
