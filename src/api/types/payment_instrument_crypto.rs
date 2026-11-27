pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaymentInstrumentCrypto {
    /// The hash of the on-chain transaction that the buyer sent to pay. Use it to find the payment from a hash that the buyer gives you. Null until the payment provider reports the transaction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_hash: Option<String>,
}

impl PaymentInstrumentCrypto {
    pub fn builder() -> PaymentInstrumentCryptoBuilder {
        <PaymentInstrumentCryptoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentInstrumentCryptoBuilder {
    transaction_hash: Option<String>,
}

impl PaymentInstrumentCryptoBuilder {
    pub fn transaction_hash(mut self, value: impl Into<String>) -> Self {
        self.transaction_hash = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PaymentInstrumentCrypto`].
    pub fn build(self) -> Result<PaymentInstrumentCrypto, BuildError> {
        Ok(PaymentInstrumentCrypto {
            transaction_hash: self.transaction_hash,
        })
    }
}
