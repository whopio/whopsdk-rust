pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaymentMethodCashapp {
    /// The ID that Cash App gives the buyer. It does not change. Null when not available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buyer_id: Option<String>,
    /// The public cashtag of the buyer on Cash App. Null when not available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cashtag: Option<String>,
}

impl PaymentMethodCashapp {
    pub fn builder() -> PaymentMethodCashappBuilder {
        <PaymentMethodCashappBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentMethodCashappBuilder {
    buyer_id: Option<String>,
    cashtag: Option<String>,
}

impl PaymentMethodCashappBuilder {
    pub fn buyer_id(mut self, value: impl Into<String>) -> Self {
        self.buyer_id = Some(value.into());
        self
    }

    pub fn cashtag(mut self, value: impl Into<String>) -> Self {
        self.cashtag = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PaymentMethodCashapp`].
    pub fn build(self) -> Result<PaymentMethodCashapp, BuildError> {
        Ok(PaymentMethodCashapp {
            buyer_id: self.buyer_id,
            cashtag: self.cashtag,
        })
    }
}
