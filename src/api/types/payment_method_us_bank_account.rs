pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaymentMethodUsBankAccount {
    /// The type of bank account, such as `checking` or `savings`. Null when not available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_type: Option<String>,
    /// The name of the bank that holds the account. Null when not available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_name: Option<String>,
    /// The last four digits of the bank account number. Null when not available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last4: Option<String>,
}

impl PaymentMethodUsBankAccount {
    pub fn builder() -> PaymentMethodUsBankAccountBuilder {
        <PaymentMethodUsBankAccountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentMethodUsBankAccountBuilder {
    account_type: Option<String>,
    bank_name: Option<String>,
    last4: Option<String>,
}

impl PaymentMethodUsBankAccountBuilder {
    pub fn account_type(mut self, value: impl Into<String>) -> Self {
        self.account_type = Some(value.into());
        self
    }

    pub fn bank_name(mut self, value: impl Into<String>) -> Self {
        self.bank_name = Some(value.into());
        self
    }

    pub fn last4(mut self, value: impl Into<String>) -> Self {
        self.last4 = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PaymentMethodUsBankAccount`].
    pub fn build(self) -> Result<PaymentMethodUsBankAccount, BuildError> {
        Ok(PaymentMethodUsBankAccount {
            account_type: self.account_type,
            bank_name: self.bank_name,
            last4: self.last4,
        })
    }
}
