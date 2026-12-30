pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CardTransaction {
    /// How the card was used. `presentment` is a normal purchase at a staffed terminal. `ecommerce` is online and `moto` is by mail or phone. Null for other methods.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorization_method: Option<CardTransactionAuthorizationMethod>,
    /// Amount the card network authorized, in USD. It can differ from `usd_amount`, which is the amount that settled. Null when the network sent no authorized amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorized_amount: Option<Money>,
    /// The card this transaction was charged to, prefixed `icrd_`.
    #[serde(default)]
    pub card_id: String,
    /// Last four digits of the card this transaction was charged to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_last4: Option<String>,
    /// Name of the card this transaction was charged to. Null when the card has no name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_name: Option<String>,
    /// The user the card is assigned to, prefixed `user_`. Null when the card has no assigned cardholder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cardholder_id: Option<String>,
    /// Cashback earned on this transaction as a USD amount. Zero for declined or ineligible transactions, and null when cashback has not been computed yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub cashback_usd_amount: Option<f64>,
    /// When the transaction was authorized, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// ISO 4217 currency code the merchant charged in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Why the transaction was declined. Null unless `status` is `declined`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declined_reason: Option<String>,
    /// Card transaction ID, prefixed `citx_`.
    #[serde(default)]
    pub id: String,
    /// True when the merchant is outside the card's home country.
    #[serde(default)]
    pub international: bool,
    /// Whop Levels points this transaction earned for the business. Negative for a refund that takes them back. For a pending transaction, the points it will earn once it settles. Null when it earns none, such as a declined transaction.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub levels_points: Option<f64>,
    /// Amount the merchant charged in their own currency. Pair with `currency`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub local_amount: Option<f64>,
    /// Merchant category label, enriched where available and otherwise as the card network reported it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_category: Option<String>,
    /// Four-digit ISO 18245 merchant category code (MCC).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_category_code: Option<String>,
    /// City of the merchant as the card network reported it. Null when the network sent a phone number, website or email address in its place.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_city: Option<String>,
    /// Country of the merchant, as an ISO 3166-1 alpha-2 code. Null when the card network sent no valid country.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_country: Option<String>,
    /// The card issuer's identifier for the merchant. It is the same for every transaction at that merchant. Null when the card issuer sent none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_external_id: Option<String>,
    /// URL of the enriched merchant logo. Null when no logo was matched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_icon_url: Option<String>,
    /// Merchant name, enriched where available and otherwise as the card network reported it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_name: Option<String>,
    /// When the card network settled the transaction, as an ISO 8601 timestamp. Null until it settles.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub posted_at: Option<String>,
    /// Merchant name exactly as the card network reported it, before enrichment. Bank statements usually show this text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_descriptor: Option<String>,
    /// Current status of the transaction.
    pub status: CardTransactionStatus,
    /// The kind of card transaction. Always `spend` today.
    pub transaction_type: CardTransactionTransactionType,
    /// Amount charged in USD. Negative when the merchant refunded the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd_amount: Option<f64>,
    /// Digital wallet used for the purchase, as the card network reported it. Null when the network reported no wallet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_name: Option<String>,
}

impl CardTransaction {
    pub fn builder() -> CardTransactionBuilder {
        <CardTransactionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CardTransactionBuilder {
    authorization_method: Option<CardTransactionAuthorizationMethod>,
    authorized_amount: Option<Money>,
    card_id: Option<String>,
    card_last4: Option<String>,
    card_name: Option<String>,
    cardholder_id: Option<String>,
    cashback_usd_amount: Option<f64>,
    created_at: Option<String>,
    currency: Option<String>,
    declined_reason: Option<String>,
    id: Option<String>,
    international: Option<bool>,
    levels_points: Option<f64>,
    local_amount: Option<f64>,
    merchant_category: Option<String>,
    merchant_category_code: Option<String>,
    merchant_city: Option<String>,
    merchant_country: Option<String>,
    merchant_external_id: Option<String>,
    merchant_icon_url: Option<String>,
    merchant_name: Option<String>,
    posted_at: Option<String>,
    statement_descriptor: Option<String>,
    status: Option<CardTransactionStatus>,
    transaction_type: Option<CardTransactionTransactionType>,
    usd_amount: Option<f64>,
    wallet_name: Option<String>,
}

impl CardTransactionBuilder {
    pub fn authorization_method(mut self, value: CardTransactionAuthorizationMethod) -> Self {
        self.authorization_method = Some(value);
        self
    }

    pub fn authorized_amount(mut self, value: Money) -> Self {
        self.authorized_amount = Some(value);
        self
    }

    pub fn card_id(mut self, value: impl Into<String>) -> Self {
        self.card_id = Some(value.into());
        self
    }

    pub fn card_last4(mut self, value: impl Into<String>) -> Self {
        self.card_last4 = Some(value.into());
        self
    }

    pub fn card_name(mut self, value: impl Into<String>) -> Self {
        self.card_name = Some(value.into());
        self
    }

    pub fn cardholder_id(mut self, value: impl Into<String>) -> Self {
        self.cardholder_id = Some(value.into());
        self
    }

    pub fn cashback_usd_amount(mut self, value: f64) -> Self {
        self.cashback_usd_amount = Some(value);
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn declined_reason(mut self, value: impl Into<String>) -> Self {
        self.declined_reason = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn international(mut self, value: bool) -> Self {
        self.international = Some(value);
        self
    }

    pub fn levels_points(mut self, value: f64) -> Self {
        self.levels_points = Some(value);
        self
    }

    pub fn local_amount(mut self, value: f64) -> Self {
        self.local_amount = Some(value);
        self
    }

    pub fn merchant_category(mut self, value: impl Into<String>) -> Self {
        self.merchant_category = Some(value.into());
        self
    }

    pub fn merchant_category_code(mut self, value: impl Into<String>) -> Self {
        self.merchant_category_code = Some(value.into());
        self
    }

    pub fn merchant_city(mut self, value: impl Into<String>) -> Self {
        self.merchant_city = Some(value.into());
        self
    }

    pub fn merchant_country(mut self, value: impl Into<String>) -> Self {
        self.merchant_country = Some(value.into());
        self
    }

    pub fn merchant_external_id(mut self, value: impl Into<String>) -> Self {
        self.merchant_external_id = Some(value.into());
        self
    }

    pub fn merchant_icon_url(mut self, value: impl Into<String>) -> Self {
        self.merchant_icon_url = Some(value.into());
        self
    }

    pub fn merchant_name(mut self, value: impl Into<String>) -> Self {
        self.merchant_name = Some(value.into());
        self
    }

    pub fn posted_at(mut self, value: impl Into<String>) -> Self {
        self.posted_at = Some(value.into());
        self
    }

    pub fn statement_descriptor(mut self, value: impl Into<String>) -> Self {
        self.statement_descriptor = Some(value.into());
        self
    }

    pub fn status(mut self, value: CardTransactionStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn transaction_type(mut self, value: CardTransactionTransactionType) -> Self {
        self.transaction_type = Some(value);
        self
    }

    pub fn usd_amount(mut self, value: f64) -> Self {
        self.usd_amount = Some(value);
        self
    }

    pub fn wallet_name(mut self, value: impl Into<String>) -> Self {
        self.wallet_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CardTransaction`].
    /// This method will fail if any of the following fields are not set:
    /// - [`card_id`](CardTransactionBuilder::card_id)
    /// - [`created_at`](CardTransactionBuilder::created_at)
    /// - [`id`](CardTransactionBuilder::id)
    /// - [`international`](CardTransactionBuilder::international)
    /// - [`status`](CardTransactionBuilder::status)
    /// - [`transaction_type`](CardTransactionBuilder::transaction_type)
    pub fn build(self) -> Result<CardTransaction, BuildError> {
        Ok(CardTransaction {
            authorization_method: self.authorization_method,
            authorized_amount: self.authorized_amount,
            card_id: self
                .card_id
                .ok_or_else(|| BuildError::missing_field("card_id"))?,
            card_last4: self.card_last4,
            card_name: self.card_name,
            cardholder_id: self.cardholder_id,
            cashback_usd_amount: self.cashback_usd_amount,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            currency: self.currency,
            declined_reason: self.declined_reason,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            international: self
                .international
                .ok_or_else(|| BuildError::missing_field("international"))?,
            levels_points: self.levels_points,
            local_amount: self.local_amount,
            merchant_category: self.merchant_category,
            merchant_category_code: self.merchant_category_code,
            merchant_city: self.merchant_city,
            merchant_country: self.merchant_country,
            merchant_external_id: self.merchant_external_id,
            merchant_icon_url: self.merchant_icon_url,
            merchant_name: self.merchant_name,
            posted_at: self.posted_at,
            statement_descriptor: self.statement_descriptor,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            transaction_type: self
                .transaction_type
                .ok_or_else(|| BuildError::missing_field("transaction_type"))?,
            usd_amount: self.usd_amount,
            wallet_name: self.wallet_name,
        })
    }
}
