pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaymentMethodIdeal {
    /// The name of the buyer's bank. Null when not available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank: Option<String>,
    /// The bank identifier code (BIC) of the buyer's bank. Null when not available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bic: Option<String>,
}

impl PaymentMethodIdeal {
    pub fn builder() -> PaymentMethodIdealBuilder {
        <PaymentMethodIdealBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentMethodIdealBuilder {
    bank: Option<String>,
    bic: Option<String>,
}

impl PaymentMethodIdealBuilder {
    pub fn bank(mut self, value: impl Into<String>) -> Self {
        self.bank = Some(value.into());
        self
    }

    pub fn bic(mut self, value: impl Into<String>) -> Self {
        self.bic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PaymentMethodIdeal`].
    pub fn build(self) -> Result<PaymentMethodIdeal, BuildError> {
        Ok(PaymentMethodIdeal {
            bank: self.bank,
            bic: self.bic,
        })
    }
}
