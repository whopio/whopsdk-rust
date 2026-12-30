pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct LedgerActivityResourceAuthorizationMethod {
    /// How the card was used. `presentment` is a normal purchase at a staffed terminal. `ecommerce` is online and `moto` is by mail or phone. Null for other methods. Null when the caller cannot read this card. Reading it needs the payout:account:read scope, and a caller limited to their own cards cannot read other cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorization_method: Option<LedgerActivityResourceAuthorizationMethodAuthorizationMethod>,
    /// Amount the card network authorized, in USD. It can differ from `usd_amount`, which is the amount that settled. Null when the network sent no authorized amount. Null when the caller cannot read this card. Reading it needs the payout:account:read scope, and a caller limited to their own cards cannot read other cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorized_amount: Option<Money>,
    /// ISO 8601 timestamp the transaction was authorized.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub authorized_at: Option<DateTime<FixedOffset>>,
    /// Identifier of the card that the transaction was charged to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_id: Option<String>,
    /// Last four digits of the card this transaction was charged to. Null when the caller cannot read this card. Reading it needs the payout:account:read scope, and a caller limited to their own cards cannot read other cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_last4: Option<String>,
    /// Name of the card this transaction was charged to. Null when the card has no name, or when `card_last4` is null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_name: Option<String>,
    /// Cashback earned on this transaction as a USD decimal string. Zero for declined or ineligible transactions; null when cashback has not been computed yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cashback_usd: Option<String>,
    /// Reason the transaction was declined (when status is declined).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declined_reason: Option<String>,
    /// Card transaction ID.
    #[serde(default)]
    pub id: String,
    /// True when the merchant is outside the card's home country. Null when the caller cannot read this card. Reading it needs the payout:account:read scope, and a caller limited to their own cards cannot read other cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub international: Option<bool>,
    /// Whop Levels points this transaction earned for the business, as a decimal string. Negative for a refund that takes them back. Null when it earns none: a transaction that hasn't settled, was declined, or was made on a personal card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub levels_points: Option<String>,
    /// Amount the merchant charged in their local currency, as a decimal string. Pair with local_currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_amount: Option<String>,
    /// ISO 4217 currency code of the merchant-charged amount in local_amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_currency: Option<String>,
    /// Merchant category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_category: Option<String>,
    /// Four-digit ISO 18245 merchant category code (MCC). Null when the caller cannot read this card. Reading it needs the payout:account:read scope, and a caller limited to their own cards cannot read other cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_category_code: Option<String>,
    /// City of the merchant as the card network reported it. Null when the network sent a phone number, website or email address in its place. Null when the caller cannot read this card. Reading it needs the payout:account:read scope, and a caller limited to their own cards cannot read other cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_city: Option<String>,
    /// Country of the merchant, as an ISO 3166-1 alpha-2 code. Null when the card network sent no valid country. Null when the caller cannot read this card. Reading it needs the payout:account:read scope, and a caller limited to their own cards cannot read other cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_country: Option<String>,
    /// The card issuer's identifier for the merchant. It is the same for every transaction at that merchant. Null when the card issuer sent none. Null when the caller cannot read this card. Reading it needs the payout:account:read scope, and a caller limited to their own cards cannot read other cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_external_id: Option<String>,
    /// Merchant icon URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_icon_url: Option<String>,
    /// Merchant display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_name: Option<String>,
    pub object: LedgerActivityResourceAuthorizationMethodObject,
    /// ISO 8601 timestamp the transaction was settled by the card network.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub posted_at: Option<DateTime<FixedOffset>>,
    /// Merchant name exactly as the card network reported it, before enrichment. Bank statements usually show this text. Null when the caller cannot read this card. Reading it needs the payout:account:read scope, and a caller limited to their own cards cannot read other cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_descriptor: Option<String>,
    /// Current card transaction status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The processor-settled USD amount as a decimal string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usd_amount: Option<String>,
    /// Digital wallet used for the purchase, as the card network reported it. Null when the network reported no wallet. Null when the caller cannot read this card. Reading it needs the payout:account:read scope, and a caller limited to their own cards cannot read other cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_name: Option<String>,
}

impl LedgerActivityResourceAuthorizationMethod {
    pub fn builder() -> LedgerActivityResourceAuthorizationMethodBuilder {
        <LedgerActivityResourceAuthorizationMethodBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LedgerActivityResourceAuthorizationMethodBuilder {
    authorization_method: Option<LedgerActivityResourceAuthorizationMethodAuthorizationMethod>,
    authorized_amount: Option<Money>,
    authorized_at: Option<DateTime<FixedOffset>>,
    card_id: Option<String>,
    card_last4: Option<String>,
    card_name: Option<String>,
    cashback_usd: Option<String>,
    declined_reason: Option<String>,
    id: Option<String>,
    international: Option<bool>,
    levels_points: Option<String>,
    local_amount: Option<String>,
    local_currency: Option<String>,
    merchant_category: Option<String>,
    merchant_category_code: Option<String>,
    merchant_city: Option<String>,
    merchant_country: Option<String>,
    merchant_external_id: Option<String>,
    merchant_icon_url: Option<String>,
    merchant_name: Option<String>,
    object: Option<LedgerActivityResourceAuthorizationMethodObject>,
    posted_at: Option<DateTime<FixedOffset>>,
    statement_descriptor: Option<String>,
    status: Option<String>,
    usd_amount: Option<String>,
    wallet_name: Option<String>,
}

impl LedgerActivityResourceAuthorizationMethodBuilder {
    pub fn authorization_method(
        mut self,
        value: LedgerActivityResourceAuthorizationMethodAuthorizationMethod,
    ) -> Self {
        self.authorization_method = Some(value);
        self
    }

    pub fn authorized_amount(mut self, value: Money) -> Self {
        self.authorized_amount = Some(value);
        self
    }

    pub fn authorized_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.authorized_at = Some(value);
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

    pub fn cashback_usd(mut self, value: impl Into<String>) -> Self {
        self.cashback_usd = Some(value.into());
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

    pub fn levels_points(mut self, value: impl Into<String>) -> Self {
        self.levels_points = Some(value.into());
        self
    }

    pub fn local_amount(mut self, value: impl Into<String>) -> Self {
        self.local_amount = Some(value.into());
        self
    }

    pub fn local_currency(mut self, value: impl Into<String>) -> Self {
        self.local_currency = Some(value.into());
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

    pub fn object(mut self, value: LedgerActivityResourceAuthorizationMethodObject) -> Self {
        self.object = Some(value);
        self
    }

    pub fn posted_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.posted_at = Some(value);
        self
    }

    pub fn statement_descriptor(mut self, value: impl Into<String>) -> Self {
        self.statement_descriptor = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn usd_amount(mut self, value: impl Into<String>) -> Self {
        self.usd_amount = Some(value.into());
        self
    }

    pub fn wallet_name(mut self, value: impl Into<String>) -> Self {
        self.wallet_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`LedgerActivityResourceAuthorizationMethod`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](LedgerActivityResourceAuthorizationMethodBuilder::id)
    /// - [`object`](LedgerActivityResourceAuthorizationMethodBuilder::object)
    pub fn build(self) -> Result<LedgerActivityResourceAuthorizationMethod, BuildError> {
        Ok(LedgerActivityResourceAuthorizationMethod {
            authorization_method: self.authorization_method,
            authorized_amount: self.authorized_amount,
            authorized_at: self.authorized_at,
            card_id: self.card_id,
            card_last4: self.card_last4,
            card_name: self.card_name,
            cashback_usd: self.cashback_usd,
            declined_reason: self.declined_reason,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            international: self.international,
            levels_points: self.levels_points,
            local_amount: self.local_amount,
            local_currency: self.local_currency,
            merchant_category: self.merchant_category,
            merchant_category_code: self.merchant_category_code,
            merchant_city: self.merchant_city,
            merchant_country: self.merchant_country,
            merchant_external_id: self.merchant_external_id,
            merchant_icon_url: self.merchant_icon_url,
            merchant_name: self.merchant_name,
            object: self
                .object
                .ok_or_else(|| BuildError::missing_field("object"))?,
            posted_at: self.posted_at,
            statement_descriptor: self.statement_descriptor,
            status: self.status,
            usd_amount: self.usd_amount,
            wallet_name: self.wallet_name,
        })
    }
}
