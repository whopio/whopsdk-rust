pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LedgerActivity {
    /// The viewer account that owns this row's ledger. Present only when the response aggregates owned accounts (include_owned_accounts=true); omitted otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<LedgerActivityAccount>,
    /// Signed amount in the currency's smallest precision units.
    #[serde(default)]
    pub amount: String,
    /// ISO 8601 timestamp when this activity affects available funds: 00:00:00 UTC on the scheduled release date for credits and debits in a pending good-funds release bucket; the posted time for credits and debits to settled available funds, including refunds, disputes and payouts. Null for activity outside these paths, including on-chain rows. The available_after/before filters use its UTC date; default activity excludes some movements, including opt-in reserves.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub available_at: Option<DateTime<FixedOffset>>,
    /// Currency for this ledger activity.
    #[serde(default)]
    pub currency: LedgerActivityCurrency,
    /// Ledger activity ID.
    #[serde(default)]
    pub id: String,
    /// The ledger account (a ldgr_ identifier) this row belongs to. Present only when the response aggregates owned accounts (include_owned_accounts=true); omitted otherwise. Pair it with `account` to scope drawers and dashboard links to the owning business.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ledger_account_id: Option<String>,
    /// The ledger line category this activity was posted under.
    pub line_type: LedgerActivityLineType,
    pub object: LedgerActivityObject,
    /// Payment related to this ledger activity. Included when rich resource hydration is enabled and the movement is tied to a payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment: Option<LedgerActivityPayment>,
    /// Payment ID for any payment-related activity, including refunds and disputes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_id: Option<String>,
    /// ID of the variant associated with the payment, when applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan_id: Option<String>,
    /// Name of the variant associated with the payment, when applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan_name: Option<String>,
    /// When the activity posted to the ledger.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub posted_at: DateTime<FixedOffset>,
    /// ID of the product associated with the payment, when applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    /// Name of the product associated with the payment, when applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_name: Option<String>,
    /// Resource associated with this ledger activity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<LedgerActivityResource>,
    /// Source of this ledger activity. Platform markup fees use object platform_fee and the ledger activity ID. Treasury pay-ins use object `crypto_offramp` and an ID prefixed `cofr_`. With `include_resource=false`, a treasury pay-in's source and a deposit's `bank_deposit_id` can be null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<LedgerActivitySource>,
    /// Dollar value of this movement as a decimal string, signed like `amount`. Converted from the posted amount at the rate that was live when the line posted — the same pricing the wallet balance chart and the financial reports use — so a crypto row carries its dollar value too. `null` for a currency Whop holds no exchange rate for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usd_amount: Option<String>,
    /// Email of the customer associated with the payment. Requires member:email:read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_email: Option<String>,
    /// ID of the customer associated with the payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// Display name of the customer associated with the payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
}

impl LedgerActivity {
    pub fn builder() -> LedgerActivityBuilder {
        <LedgerActivityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LedgerActivityBuilder {
    account: Option<LedgerActivityAccount>,
    amount: Option<String>,
    available_at: Option<DateTime<FixedOffset>>,
    currency: Option<LedgerActivityCurrency>,
    id: Option<String>,
    ledger_account_id: Option<String>,
    line_type: Option<LedgerActivityLineType>,
    object: Option<LedgerActivityObject>,
    payment: Option<LedgerActivityPayment>,
    payment_id: Option<String>,
    plan_id: Option<String>,
    plan_name: Option<String>,
    posted_at: Option<DateTime<FixedOffset>>,
    product_id: Option<String>,
    product_name: Option<String>,
    resource: Option<LedgerActivityResource>,
    source: Option<LedgerActivitySource>,
    usd_amount: Option<String>,
    user_email: Option<String>,
    user_id: Option<String>,
    user_name: Option<String>,
}

impl LedgerActivityBuilder {
    pub fn account(mut self, value: LedgerActivityAccount) -> Self {
        self.account = Some(value);
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn available_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.available_at = Some(value);
        self
    }

    pub fn currency(mut self, value: LedgerActivityCurrency) -> Self {
        self.currency = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn ledger_account_id(mut self, value: impl Into<String>) -> Self {
        self.ledger_account_id = Some(value.into());
        self
    }

    pub fn line_type(mut self, value: LedgerActivityLineType) -> Self {
        self.line_type = Some(value);
        self
    }

    pub fn object(mut self, value: LedgerActivityObject) -> Self {
        self.object = Some(value);
        self
    }

    pub fn payment(mut self, value: LedgerActivityPayment) -> Self {
        self.payment = Some(value);
        self
    }

    pub fn payment_id(mut self, value: impl Into<String>) -> Self {
        self.payment_id = Some(value.into());
        self
    }

    pub fn plan_id(mut self, value: impl Into<String>) -> Self {
        self.plan_id = Some(value.into());
        self
    }

    pub fn plan_name(mut self, value: impl Into<String>) -> Self {
        self.plan_name = Some(value.into());
        self
    }

    pub fn posted_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.posted_at = Some(value);
        self
    }

    pub fn product_id(mut self, value: impl Into<String>) -> Self {
        self.product_id = Some(value.into());
        self
    }

    pub fn product_name(mut self, value: impl Into<String>) -> Self {
        self.product_name = Some(value.into());
        self
    }

    pub fn resource(mut self, value: LedgerActivityResource) -> Self {
        self.resource = Some(value);
        self
    }

    pub fn source(mut self, value: LedgerActivitySource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn usd_amount(mut self, value: impl Into<String>) -> Self {
        self.usd_amount = Some(value.into());
        self
    }

    pub fn user_email(mut self, value: impl Into<String>) -> Self {
        self.user_email = Some(value.into());
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn user_name(mut self, value: impl Into<String>) -> Self {
        self.user_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`LedgerActivity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](LedgerActivityBuilder::amount)
    /// - [`currency`](LedgerActivityBuilder::currency)
    /// - [`id`](LedgerActivityBuilder::id)
    /// - [`line_type`](LedgerActivityBuilder::line_type)
    /// - [`object`](LedgerActivityBuilder::object)
    /// - [`posted_at`](LedgerActivityBuilder::posted_at)
    pub fn build(self) -> Result<LedgerActivity, BuildError> {
        Ok(LedgerActivity {
            account: self.account,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            available_at: self.available_at,
            currency: self
                .currency
                .ok_or_else(|| BuildError::missing_field("currency"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            ledger_account_id: self.ledger_account_id,
            line_type: self
                .line_type
                .ok_or_else(|| BuildError::missing_field("line_type"))?,
            object: self
                .object
                .ok_or_else(|| BuildError::missing_field("object"))?,
            payment: self.payment,
            payment_id: self.payment_id,
            plan_id: self.plan_id,
            plan_name: self.plan_name,
            posted_at: self
                .posted_at
                .ok_or_else(|| BuildError::missing_field("posted_at"))?,
            product_id: self.product_id,
            product_name: self.product_name,
            resource: self.resource,
            source: self.source,
            usd_amount: self.usd_amount,
            user_email: self.user_email,
            user_id: self.user_id,
            user_name: self.user_name,
        })
    }
}
