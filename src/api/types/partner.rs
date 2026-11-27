pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Partner {
    /// The business whose `payout_rates` these are, prefixed `biz_`, when the request sent `account_id`. `null` when the rates are the caller's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Whether the user finished the partner certification course: every visible quiz and knowledge check has a passing result, or, when the course has none, every visible lesson is marked completed.
    #[serde(default)]
    pub certification_complete: bool,
    /// When the user joined the partner program, as an ISO 8601 timestamp. Null when they have not joined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joined_at: Option<String>,
    /// How many leads the partner can hold at once. A waiting lead offer takes a slot, and so does a lead accepted in the last 30 days whose business has made $1 or less.
    #[serde(default)]
    pub lead_slot_limit: i64,
    /// How many of the partner's lead slots are taken now.
    #[serde(default)]
    pub lead_slots_used: i64,
    #[serde(default)]
    pub payout_rates: Vec<PartnerPayoutTier>,
    /// Number of active first-tier business referrals attributed to the partner, excluding deleted businesses.
    #[serde(default)]
    pub referred_businesses_count: i64,
    /// The user who referred this user. Deprecated: no longer populated. Always `null`.
    /// DEPRECATED: No longer populated. Always null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referring_partner: Option<UserSummary>,
    /// The authenticated partner's public profile.
    #[serde(default)]
    pub user: UserSummary,
    /// Whether the user has a pending or approved personal entry on the Verified Partner waitlist.
    #[serde(default)]
    pub verification_waitlist_joined: bool,
    /// When the user became a verified Whop Partner, as an ISO 8601 timestamp. `null` if not verified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whop_partner_verified_at: Option<String>,
}

impl Partner {
    pub fn builder() -> PartnerBuilder {
        <PartnerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PartnerBuilder {
    account_id: Option<String>,
    certification_complete: Option<bool>,
    joined_at: Option<String>,
    lead_slot_limit: Option<i64>,
    lead_slots_used: Option<i64>,
    payout_rates: Option<Vec<PartnerPayoutTier>>,
    referred_businesses_count: Option<i64>,
    referring_partner: Option<UserSummary>,
    user: Option<UserSummary>,
    verification_waitlist_joined: Option<bool>,
    whop_partner_verified_at: Option<String>,
}

impl PartnerBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn certification_complete(mut self, value: bool) -> Self {
        self.certification_complete = Some(value);
        self
    }

    pub fn joined_at(mut self, value: impl Into<String>) -> Self {
        self.joined_at = Some(value.into());
        self
    }

    pub fn lead_slot_limit(mut self, value: i64) -> Self {
        self.lead_slot_limit = Some(value);
        self
    }

    pub fn lead_slots_used(mut self, value: i64) -> Self {
        self.lead_slots_used = Some(value);
        self
    }

    pub fn payout_rates(mut self, value: Vec<PartnerPayoutTier>) -> Self {
        self.payout_rates = Some(value);
        self
    }

    pub fn referred_businesses_count(mut self, value: i64) -> Self {
        self.referred_businesses_count = Some(value);
        self
    }

    pub fn referring_partner(mut self, value: UserSummary) -> Self {
        self.referring_partner = Some(value);
        self
    }

    pub fn user(mut self, value: UserSummary) -> Self {
        self.user = Some(value);
        self
    }

    pub fn verification_waitlist_joined(mut self, value: bool) -> Self {
        self.verification_waitlist_joined = Some(value);
        self
    }

    pub fn whop_partner_verified_at(mut self, value: impl Into<String>) -> Self {
        self.whop_partner_verified_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Partner`].
    /// This method will fail if any of the following fields are not set:
    /// - [`certification_complete`](PartnerBuilder::certification_complete)
    /// - [`lead_slot_limit`](PartnerBuilder::lead_slot_limit)
    /// - [`lead_slots_used`](PartnerBuilder::lead_slots_used)
    /// - [`payout_rates`](PartnerBuilder::payout_rates)
    /// - [`referred_businesses_count`](PartnerBuilder::referred_businesses_count)
    /// - [`user`](PartnerBuilder::user)
    /// - [`verification_waitlist_joined`](PartnerBuilder::verification_waitlist_joined)
    pub fn build(self) -> Result<Partner, BuildError> {
        Ok(Partner {
            account_id: self.account_id,
            certification_complete: self
                .certification_complete
                .ok_or_else(|| BuildError::missing_field("certification_complete"))?,
            joined_at: self.joined_at,
            lead_slot_limit: self
                .lead_slot_limit
                .ok_or_else(|| BuildError::missing_field("lead_slot_limit"))?,
            lead_slots_used: self
                .lead_slots_used
                .ok_or_else(|| BuildError::missing_field("lead_slots_used"))?,
            payout_rates: self
                .payout_rates
                .ok_or_else(|| BuildError::missing_field("payout_rates"))?,
            referred_businesses_count: self
                .referred_businesses_count
                .ok_or_else(|| BuildError::missing_field("referred_businesses_count"))?,
            referring_partner: self.referring_partner,
            user: self.user.ok_or_else(|| BuildError::missing_field("user"))?,
            verification_waitlist_joined: self
                .verification_waitlist_joined
                .ok_or_else(|| BuildError::missing_field("verification_waitlist_joined"))?,
            whop_partner_verified_at: self.whop_partner_verified_at,
        })
    }
}
