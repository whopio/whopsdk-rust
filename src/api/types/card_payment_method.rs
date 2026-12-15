pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CardPaymentMethod {
    /// The brand, last four digits, and expiration of the card.
    #[serde(default)]
    pub card: PaymentMethodCard,
    /// When the payment method was saved, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// Whether the card has the payer identity document that its payment provider requires.
    #[serde(default)]
    pub has_payer_document: bool,
    /// Every rendition of the icon for this payment method. A saved card has the icon of its brand, such as Visa, and not the generic card icon.
    #[serde(default)]
    pub icons: PaymentMethodIcons,
    /// The ID of the saved payment method, prefixed `payt_`.
    #[serde(default)]
    pub id: String,
    /// The type of payment method saved, such as `card` or `us_bank_account`.
    pub payment_method_type: PaymentMethodTypes,
}

impl CardPaymentMethod {
    pub fn builder() -> CardPaymentMethodBuilder {
        <CardPaymentMethodBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CardPaymentMethodBuilder {
    card: Option<PaymentMethodCard>,
    created_at: Option<String>,
    has_payer_document: Option<bool>,
    icons: Option<PaymentMethodIcons>,
    id: Option<String>,
    payment_method_type: Option<PaymentMethodTypes>,
}

impl CardPaymentMethodBuilder {
    pub fn card(mut self, value: PaymentMethodCard) -> Self {
        self.card = Some(value);
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn has_payer_document(mut self, value: bool) -> Self {
        self.has_payer_document = Some(value);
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

    /// Consumes the builder and constructs a [`CardPaymentMethod`].
    /// This method will fail if any of the following fields are not set:
    /// - [`card`](CardPaymentMethodBuilder::card)
    /// - [`created_at`](CardPaymentMethodBuilder::created_at)
    /// - [`has_payer_document`](CardPaymentMethodBuilder::has_payer_document)
    /// - [`icons`](CardPaymentMethodBuilder::icons)
    /// - [`id`](CardPaymentMethodBuilder::id)
    /// - [`payment_method_type`](CardPaymentMethodBuilder::payment_method_type)
    pub fn build(self) -> Result<CardPaymentMethod, BuildError> {
        Ok(CardPaymentMethod {
            card: self.card.ok_or_else(|| BuildError::missing_field("card"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            has_payer_document: self
                .has_payer_document
                .ok_or_else(|| BuildError::missing_field("has_payer_document"))?,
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
