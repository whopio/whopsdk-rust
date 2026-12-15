pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "typename")]
#[non_exhaustive]
pub enum PaymentMethodListItem {
    #[non_exhaustive]
    BasePaymentMethod {
        #[serde(flatten)]
        data: BasePaymentMethod,
    },

    #[non_exhaustive]
    CardPaymentMethod {
        #[serde(flatten)]
        data: CardPaymentMethod,
    },

    #[non_exhaustive]
    CashappPaymentMethod {
        #[serde(flatten)]
        data: CashappPaymentMethod,
    },

    #[non_exhaustive]
    IdealPaymentMethod {
        #[serde(flatten)]
        data: IdealPaymentMethod,
    },

    #[non_exhaustive]
    SepaDebitPaymentMethod {
        #[serde(flatten)]
        data: SepaDebitPaymentMethod,
    },

    #[non_exhaustive]
    UsBankAccountPaymentMethod {
        #[serde(flatten)]
        data: UsBankAccountPaymentMethod,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl PaymentMethodListItem {
    pub fn base_payment_method(data: BasePaymentMethod) -> Self {
        Self::BasePaymentMethod { data }
    }

    pub fn card_payment_method(data: CardPaymentMethod) -> Self {
        Self::CardPaymentMethod { data }
    }

    pub fn cashapp_payment_method(data: CashappPaymentMethod) -> Self {
        Self::CashappPaymentMethod { data }
    }

    pub fn ideal_payment_method(data: IdealPaymentMethod) -> Self {
        Self::IdealPaymentMethod { data }
    }

    pub fn sepa_debit_payment_method(data: SepaDebitPaymentMethod) -> Self {
        Self::SepaDebitPaymentMethod { data }
    }

    pub fn us_bank_account_payment_method(data: UsBankAccountPaymentMethod) -> Self {
        Self::UsBankAccountPaymentMethod { data }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
