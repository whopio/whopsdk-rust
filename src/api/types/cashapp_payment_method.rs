pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CashappPaymentMethod {
    /// The cashtag and Cash App ID of the buyer.
    #[serde(default)]
    pub cashapp: PaymentMethodCashapp,
    /// When the payment method was saved, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// Every rendition of the icon for this payment method. A saved card has the icon of its brand, such as Visa, and not the generic card icon.
    #[serde(default)]
    pub icons: PaymentMethodIcons,
    /// The ID of the saved payment method, prefixed `payt_`.
    #[serde(default)]
    pub id: String,
    /// The type of payment method saved, such as `card` or `us_bank_account`.
    pub payment_method_type: PaymentMethodTypes,
}

impl CashappPaymentMethod {
    pub fn builder() -> CashappPaymentMethodBuilder {
        <CashappPaymentMethodBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CashappPaymentMethodBuilder {
    cashapp: Option<PaymentMethodCashapp>,
    created_at: Option<String>,
    icons: Option<PaymentMethodIcons>,
    id: Option<String>,
    payment_method_type: Option<PaymentMethodTypes>,
}

impl CashappPaymentMethodBuilder {
    pub fn cashapp(mut self, value: PaymentMethodCashapp) -> Self {
        self.cashapp = Some(value);
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn icons(mut self, value: PaymentMethodIcons) -> Self {
        self.icons = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn payment_method_type(mut self, value: PaymentMethodTypes) -> Self {
        self.payment_method_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CashappPaymentMethod`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cashapp`](CashappPaymentMethodBuilder::cashapp)
    /// - [`created_at`](CashappPaymentMethodBuilder::created_at)
    /// - [`icons`](CashappPaymentMethodBuilder::icons)
    /// - [`id`](CashappPaymentMethodBuilder::id)
    /// - [`payment_method_type`](CashappPaymentMethodBuilder::payment_method_type)
    pub fn build(self) -> Result<CashappPaymentMethod, BuildError> {
        Ok(CashappPaymentMethod {
            cashapp: self
                .cashapp
                .ok_or_else(|| BuildError::missing_field("cashapp"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            icons: self
                .icons
                .ok_or_else(|| BuildError::missing_field("icons"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            payment_method_type: self
                .payment_method_type
                .ok_or_else(|| BuildError::missing_field("payment_method_type"))?,
        })
    }
}
