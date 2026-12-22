pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PaymentRuleCheckShares {
    /// The billing address result for this sample.
    #[serde(default)]
    pub avs: PaymentRuleCheckShare,
    /// The card security code result for this sample.
    #[serde(default)]
    pub cvv: PaymentRuleCheckShare,
}

impl PaymentRuleCheckShares {
    pub fn builder() -> PaymentRuleCheckSharesBuilder {
        <PaymentRuleCheckSharesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentRuleCheckSharesBuilder {
    avs: Option<PaymentRuleCheckShare>,
    cvv: Option<PaymentRuleCheckShare>,
}

impl PaymentRuleCheckSharesBuilder {
    pub fn avs(mut self, value: PaymentRuleCheckShare) -> Self {
        self.avs = Some(value);
        self
    }

    pub fn cvv(mut self, value: PaymentRuleCheckShare) -> Self {
        self.cvv = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PaymentRuleCheckShares`].
    /// This method will fail if any of the following fields are not set:
    /// - [`avs`](PaymentRuleCheckSharesBuilder::avs)
    /// - [`cvv`](PaymentRuleCheckSharesBuilder::cvv)
    pub fn build(self) -> Result<PaymentRuleCheckShares, BuildError> {
        Ok(PaymentRuleCheckShares {
            avs: self.avs.ok_or_else(|| BuildError::missing_field("avs"))?,
            cvv: self.cvv.ok_or_else(|| BuildError::missing_field("cvv"))?,
        })
    }
}
