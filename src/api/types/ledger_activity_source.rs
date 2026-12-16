pub use crate::prelude::*;

/// Source of this ledger activity. Platform markup fees use object `platform_fee` and the ledger activity ID. Treasury pay-ins use object `crypto_offramp` and an ID prefixed `cofr_`. With `include_resource=false`, a treasury pay-in's source and a deposit's `bank_deposit_id` can be null.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct LedgerActivitySource {
    /// ID of the account that runs the ad campaign (ad_campaign sources only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Payout amount as a decimal number in the destination currency. Present only on `withdrawal` sources. Requires `payout:withdrawal:read`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_float: Option<f64>,
    /// ID of the bank deposit that this on-chain deposit delivered, prefixed `vbt_`. Present only on onchain_transaction sources for bank deposits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_deposit_id: Option<String>,
    /// Card brand used by the payment source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_brand: Option<String>,
    /// Chain the deposit landed on, for example plasma (onchain_transaction sources only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<String>,
    /// The airdrop's claim URL. Null unless the caller can manage claim links on the funding account or withdraw from the funding personal balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claim_url: Option<String>,
    /// Payout creation time as an ISO 8601 timestamp (payout sources only; requires payout:withdrawal:read).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<FixedOffset>>,
    /// User who requested the withdrawal. Null for system-generated withdrawals or without payout:withdrawal:read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by_user: Option<UserSummary>,
    /// Estimated arrival as an ISO 8601 timestamp (payout sources only; requires payout:withdrawal:read).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_arrival: Option<DateTime<FixedOffset>>,
    /// Total withdrawal fees, including markup fees. Requires payout:withdrawal:read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_amount: Option<Money>,
    /// Action that generated a platform markup fee: deposit, swap, transfer, card_spend, or payout. Present for platform_markup_fee and platform_markup_fee_payout, including when include_resource is false. Null when the originating action is unavailable; omitted on other source types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_kind: Option<LedgerActivitySourceFeeKind>,
    /// Whether withdrawal fees are inclusive or exclusive. Requires payout:withdrawal:read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_type: Option<LedgerActivitySourceFeeType>,
    /// Amount converted out of from_currency as a decimal string (swap sources only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_amount: Option<String>,
    /// Lowercase currency code converted from (swap sources only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_currency: Option<String>,
    /// Whether the settlement moved more payments than `payment_ids` lists. Present only on settlement sources in `financial_activity.funds_available`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_more_payment_ids: Option<bool>,
    #[serde(default)]
    pub id: String,
    /// Memo attached to the transfer, payout, or bank_deposit source, or null when none was provided (on payout sources requires payout:withdrawal:read).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default)]
    pub object: String,
    /// On payout sources, the name of the entity processing the payout (requires payout:withdrawal:read). On bank_deposit sources, the name of the account that sent the deposit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payer_name: Option<String>,
    /// Total charged by the payment source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_amount: Option<Money>,
    /// IDs of the payments whose funds this settlement moved to the available balance, prefixed `pay_`, up to 1,000. Present only on settlement sources in `financial_activity.funds_available`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_ids: Option<Vec<String>>,
    /// Payment method used by the payment source. On bank_deposit sources, the transfer rail: `wire`, `ach`, or `rtp`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_type: Option<String>,
    /// Processor used by the payment source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_processor: Option<String>,
    /// Withdrawal principal sent to the destination, excluding fees, in the withdrawal currency. Requires payout:withdrawal:read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_amount: Option<Money>,
    /// Payout destination display info (payout sources only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_destination: Option<LedgerActivitySourcePayoutDestination>,
    /// Saved payout destination nickname (payout sources only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_token_nickname: Option<String>,
    /// Why the activity happened. On transfer sources this is the transfer reason, for example pool_top_up or bounty_return. A capital_transfer reason marks Capital funding, whose counterparty resource is null. On payout sources it explains why the payout was canceled, denied, or failed (requires payout:withdrawal:read), and it is null while the payout is progressing normally.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Whether this payout is currently held for manual risk review (payout sources only; requires payout:withdrawal:read).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub risk_review_hold: Option<bool>,
    /// On onchain_transaction sources, the sender wallet address or onramp provider identifier. On bank_deposit sources, the last four digits of the sending bank account, such as `••••1547`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_address: Option<String>,
    /// Lifecycle status. On payout sources this is the payout status (requires payout:withdrawal:read); on airdrop_link sources it is the claim-link status (ungated); on payment and top-up sources it is the friendly payment status such as succeeded/pending/failed (ungated); on bank_deposit sources it is succeeded, reversal_in_progress or reversed (ungated).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Name of the ad campaign the spend, payout, or funding belongs to (ad_campaign sources only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Amount received in to_currency as a decimal string (swap sources only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_amount: Option<String>,
    /// Lowercase currency code converted to (swap sources only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_currency: Option<String>,
    /// Bank trace reference for the withdrawal. Requires payout:withdrawal:read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace_code: Option<String>,
    /// On-chain transaction hash (onchain_transaction, swap, and crypto_offramp sources only). On crypto_offramp sources, this is the wallet send that funded the pay-in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tx_hash: Option<String>,
    /// Additional properties that are not part of the defined schema.
    #[serde(flatten)]
    pub extra: std::collections::HashMap<String, serde_json::Value>,
}

impl LedgerActivitySource {
    pub fn builder() -> LedgerActivitySourceBuilder {
        <LedgerActivitySourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LedgerActivitySourceBuilder {
    account_id: Option<String>,
    amount_float: Option<f64>,
    bank_deposit_id: Option<String>,
    card_brand: Option<String>,
    chain: Option<String>,
    claim_url: Option<String>,
    created_at: Option<DateTime<FixedOffset>>,
    created_by_user: Option<UserSummary>,
    estimated_arrival: Option<DateTime<FixedOffset>>,
    fee_amount: Option<Money>,
    fee_kind: Option<LedgerActivitySourceFeeKind>,
    fee_type: Option<LedgerActivitySourceFeeType>,
    from_amount: Option<String>,
    from_currency: Option<String>,
    has_more_payment_ids: Option<bool>,
    id: Option<String>,
    notes: Option<String>,
    object: Option<String>,
    payer_name: Option<String>,
    payment_amount: Option<Money>,
    payment_ids: Option<Vec<String>>,
    payment_method_type: Option<String>,
    payment_processor: Option<String>,
    payout_amount: Option<Money>,
    payout_destination: Option<LedgerActivitySourcePayoutDestination>,
    payout_token_nickname: Option<String>,
    reason: Option<String>,
    risk_review_hold: Option<bool>,
    sender_address: Option<String>,
    status: Option<String>,
    title: Option<String>,
    to_amount: Option<String>,
    to_currency: Option<String>,
    trace_code: Option<String>,
    tx_hash: Option<String>,
}

impl LedgerActivitySourceBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn amount_float(mut self, value: f64) -> Self {
        self.amount_float = Some(value);
        self
    }

    pub fn bank_deposit_id(mut self, value: impl Into<String>) -> Self {
        self.bank_deposit_id = Some(value.into());
        self
    }

    pub fn card_brand(mut self, value: impl Into<String>) -> Self {
        self.card_brand = Some(value.into());
        self
    }

    pub fn chain(mut self, value: impl Into<String>) -> Self {
        self.chain = Some(value.into());
        self
    }

    pub fn claim_url(mut self, value: impl Into<String>) -> Self {
        self.claim_url = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn created_by_user(mut self, value: UserSummary) -> Self {
        self.created_by_user = Some(value);
        self
    }

    pub fn estimated_arrival(mut self, value: DateTime<FixedOffset>) -> Self {
        self.estimated_arrival = Some(value);
        self
    }

    pub fn fee_amount(mut self, value: Money) -> Self {
        self.fee_amount = Some(value);
        self
    }

    pub fn fee_kind(mut self, value: LedgerActivitySourceFeeKind) -> Self {
        self.fee_kind = Some(value);
        self
    }

    pub fn fee_type(mut self, value: LedgerActivitySourceFeeType) -> Self {
        self.fee_type = Some(value);
        self
    }

    pub fn from_amount(mut self, value: impl Into<String>) -> Self {
        self.from_amount = Some(value.into());
        self
    }

    pub fn from_currency(mut self, value: impl Into<String>) -> Self {
        self.from_currency = Some(value.into());
        self
    }

    pub fn has_more_payment_ids(mut self, value: bool) -> Self {
        self.has_more_payment_ids = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn notes(mut self, value: impl Into<String>) -> Self {
        self.notes = Some(value.into());
        self
    }

    pub fn object(mut self, value: impl Into<String>) -> Self {
        self.object = Some(value.into());
        self
    }

    pub fn payer_name(mut self, value: impl Into<String>) -> Self {
        self.payer_name = Some(value.into());
        self
    }

    pub fn payment_amount(mut self, value: Money) -> Self {
        self.payment_amount = Some(value);
        self
    }

    pub fn payment_ids(mut self, value: Vec<String>) -> Self {
        self.payment_ids = Some(value);
        self
    }

    pub fn payment_method_type(mut self, value: impl Into<String>) -> Self {
        self.payment_method_type = Some(value.into());
        self
    }

    pub fn payment_processor(mut self, value: impl Into<String>) -> Self {
        self.payment_processor = Some(value.into());
        self
    }

    pub fn payout_amount(mut self, value: Money) -> Self {
        self.payout_amount = Some(value);
        self
    }

    pub fn payout_destination(mut self, value: LedgerActivitySourcePayoutDestination) -> Self {
        self.payout_destination = Some(value);
        self
    }

    pub fn payout_token_nickname(mut self, value: impl Into<String>) -> Self {
        self.payout_token_nickname = Some(value.into());
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    pub fn risk_review_hold(mut self, value: bool) -> Self {
        self.risk_review_hold = Some(value);
        self
    }

    pub fn sender_address(mut self, value: impl Into<String>) -> Self {
        self.sender_address = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn to_amount(mut self, value: impl Into<String>) -> Self {
        self.to_amount = Some(value.into());
        self
    }

    pub fn to_currency(mut self, value: impl Into<String>) -> Self {
        self.to_currency = Some(value.into());
        self
    }

    pub fn trace_code(mut self, value: impl Into<String>) -> Self {
        self.trace_code = Some(value.into());
        self
    }

    pub fn tx_hash(mut self, value: impl Into<String>) -> Self {
        self.tx_hash = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`LedgerActivitySource`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](LedgerActivitySourceBuilder::id)
    /// - [`object`](LedgerActivitySourceBuilder::object)
    pub fn build(self) -> Result<LedgerActivitySource, BuildError> {
        Ok(LedgerActivitySource {
            account_id: self.account_id,
            amount_float: self.amount_float,
            bank_deposit_id: self.bank_deposit_id,
            card_brand: self.card_brand,
            chain: self.chain,
            claim_url: self.claim_url,
            created_at: self.created_at,
            created_by_user: self.created_by_user,
            estimated_arrival: self.estimated_arrival,
            fee_amount: self.fee_amount,
            fee_kind: self.fee_kind,
            fee_type: self.fee_type,
            from_amount: self.from_amount,
            from_currency: self.from_currency,
            has_more_payment_ids: self.has_more_payment_ids,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            notes: self.notes,
            object: self
                .object
                .ok_or_else(|| BuildError::missing_field("object"))?,
            payer_name: self.payer_name,
            payment_amount: self.payment_amount,
            payment_ids: self.payment_ids,
            payment_method_type: self.payment_method_type,
            payment_processor: self.payment_processor,
            payout_amount: self.payout_amount,
            payout_destination: self.payout_destination,
            payout_token_nickname: self.payout_token_nickname,
            reason: self.reason,
            risk_review_hold: self.risk_review_hold,
            sender_address: self.sender_address,
            status: self.status,
            title: self.title,
            to_amount: self.to_amount,
            to_currency: self.to_currency,
            trace_code: self.trace_code,
            tx_hash: self.tx_hash,
            extra: Default::default(),
        })
    }
}
