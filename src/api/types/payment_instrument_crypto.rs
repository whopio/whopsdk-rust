pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaymentInstrumentCrypto {
    /// Address that the buyer was asked to send `token` to on `network`. Null when the payment provider has not reported it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deposit_address: Option<String>,
    /// Name of the blockchain network that the buyer paid on, for example `Base` or `Solana`. Null when the payment provider has not reported it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<String>,
    /// Address of the wallet that sent the payment. A payment from an exchange can come from a shared wallet that is not the buyer's own. Null when the payment provider has not reported it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_address: Option<String>,
    /// Symbol of the token that the buyer paid with, for example `USDC`. Null when the payment provider has not reported it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// Amount of `token` that the payment asked the buyer to send, as a decimal string in whole token units, for example `25.5`. Null when the payment provider has not reported it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_amount: Option<String>,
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
    deposit_address: Option<String>,
    network: Option<String>,
    sender_address: Option<String>,
    token: Option<String>,
    token_amount: Option<String>,
    transaction_hash: Option<String>,
}

impl PaymentInstrumentCryptoBuilder {
    pub fn deposit_address(mut self, value: impl Into<String>) -> Self {
        self.deposit_address = Some(value.into());
        self
    }

    pub fn network(mut self, value: impl Into<String>) -> Self {
        self.network = Some(value.into());
        self
    }

    pub fn sender_address(mut self, value: impl Into<String>) -> Self {
        self.sender_address = Some(value.into());
        self
    }

    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    pub fn token_amount(mut self, value: impl Into<String>) -> Self {
        self.token_amount = Some(value.into());
        self
    }

    pub fn transaction_hash(mut self, value: impl Into<String>) -> Self {
        self.transaction_hash = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PaymentInstrumentCrypto`].
    pub fn build(self) -> Result<PaymentInstrumentCrypto, BuildError> {
        Ok(PaymentInstrumentCrypto {
            deposit_address: self.deposit_address,
            network: self.network,
            sender_address: self.sender_address,
            token: self.token,
            token_amount: self.token_amount,
            transaction_hash: self.transaction_hash,
        })
    }
}
