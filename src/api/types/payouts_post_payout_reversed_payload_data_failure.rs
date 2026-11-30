pub use crate::prelude::*;

/// Why the payout ended without paying, or why it reversed after settlement. Present on failed, canceled, denied, and reversed payouts; `null` otherwise.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PostPayoutReversedPayloadDataFailure {
    /// Classified failure code from the maintained error catalog.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// The effective time of the reversal that put the funds back in the balance — `null` if they never left it or have not returned yet. Set only once the return is confirmed in the ledger; the ledger posting itself can land moments after this time.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub funds_returned_at: Option<DateTime<FixedOffset>>,
    /// The provider limit reached by the payout when `code` is `provider_daily_limit_reached`. `null` when the failure does not carry a limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<PayoutFailureLimit>,
    /// Human-readable explanation of the failure. Callers holding `payout:destination:read` may receive text personalized to the destination. Other callers get the generic catalog message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// What to do before a new payout can succeed. `withdraw_again` means that the payout method needs no change. `null` when the failure has no code from the error catalog, or when the account owner canceled the payout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_step: Option<PostPayoutReversedPayloadDataFailureNextStep>,
}

impl PostPayoutReversedPayloadDataFailure {
    pub fn builder() -> PostPayoutReversedPayloadDataFailureBuilder {
        <PostPayoutReversedPayloadDataFailureBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostPayoutReversedPayloadDataFailureBuilder {
    code: Option<String>,
    funds_returned_at: Option<DateTime<FixedOffset>>,
    limit: Option<PayoutFailureLimit>,
    message: Option<String>,
    next_step: Option<PostPayoutReversedPayloadDataFailureNextStep>,
}

impl PostPayoutReversedPayloadDataFailureBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn funds_returned_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.funds_returned_at = Some(value);
        self
    }

    pub fn limit(mut self, value: PayoutFailureLimit) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn next_step(mut self, value: PostPayoutReversedPayloadDataFailureNextStep) -> Self {
        self.next_step = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostPayoutReversedPayloadDataFailure`].
    pub fn build(self) -> Result<PostPayoutReversedPayloadDataFailure, BuildError> {
        Ok(PostPayoutReversedPayloadDataFailure {
            code: self.code,
            funds_returned_at: self.funds_returned_at,
            limit: self.limit,
            message: self.message,
            next_step: self.next_step,
        })
    }
}
