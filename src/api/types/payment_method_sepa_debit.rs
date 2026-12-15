pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaymentMethodSepaDebit {
    /// The code of the bank that holds the account. Null when not available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_code: Option<String>,
    /// The code of the bank branch that holds the account. Null when not available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch_code: Option<String>,
    /// The country of the bank account, as an ISO 3166-1 alpha-2 code. Null when not available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// The last four digits of the IBAN. Null when not available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last4: Option<String>,
}

impl PaymentMethodSepaDebit {
    pub fn builder() -> PaymentMethodSepaDebitBuilder {
        <PaymentMethodSepaDebitBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentMethodSepaDebitBuilder {
    bank_code: Option<String>,
    branch_code: Option<String>,
    country: Option<String>,
    last4: Option<String>,
}

impl PaymentMethodSepaDebitBuilder {
    pub fn bank_code(mut self, value: impl Into<String>) -> Self {
        self.bank_code = Some(value.into());
        self
    }

    pub fn branch_code(mut self, value: impl Into<String>) -> Self {
        self.branch_code = Some(value.into());
        self
    }

    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn last4(mut self, value: impl Into<String>) -> Self {
        self.last4 = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PaymentMethodSepaDebit`].
    pub fn build(self) -> Result<PaymentMethodSepaDebit, BuildError> {
        Ok(PaymentMethodSepaDebit {
            bank_code: self.bank_code,
            branch_code: self.branch_code,
            country: self.country,
            last4: self.last4,
        })
    }
}
