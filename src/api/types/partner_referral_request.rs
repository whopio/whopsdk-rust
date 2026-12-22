pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PartnerReferralRequest {
    /// Business receiving the request, when one is assigned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<StorefrontAccount>,
    /// The partner's team membership this referral was created for, prefixed `ausr_`. `null` when the referral is personal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorized_user_id: Option<String>,
    /// Unique referral code, when assigned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// When the request was created, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// When a lead offer stops taking a response, as an ISO 8601 timestamp. `null` for other request types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// Partner referral request ID, prefixed `prfr_`.
    #[serde(default)]
    pub id: String,
    /// The business's signup answers and setup steps on a lead offer. Only the partner it was offered to sees them. `null` for anyone else and for other request types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lead: Option<PartnerReferralRequestLead>,
    /// Maximum permitted redemptions, when limited.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_redemptions: Option<i64>,
    /// The partner's member record this referral was created for, prefixed `mber_`, when their role on that business is held on their member record. `null` otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_id: Option<String>,
    /// Message from the partner to the business owner, sent with an attribution request. `null` when the partner sent no message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Name of the referral link, up to 255 characters. `null` when the link has no name or the request is not a link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Public profile of the partner associated with this referral request.
    #[serde(default)]
    pub partner: UserSummary,
    /// The partner's team account that this referral counts toward. `null` for a personal referral. A lead offer counts toward the partner-mode team where the partner earned the most in the last 30 days, or the newest on a tie. It is set when the offer is made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referring_account: Option<AccountSummary>,
    /// How the referral request was initiated.
    pub request_type: PartnerReferralRequestRequestType,
    #[serde(default)]
    pub rewards: Vec<PartnerReferralReward>,
    /// The approval state, or `null` for requests without an approval process. A lead offer that gets no answer before `expires_at` becomes `cancelled`. A lead a partner holds is `not_started` until its business submits a setup step, then `pending`. It becomes `accepted` once a setup step is approved and the business has made sales.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<PartnerReferralRequestStatus>,
    /// Why the request reached its status. `expired` means a lead offer got no answer before `expires_at`. `passed` means the partner turned down a lead offer. `withdrawn` means the partner cancelled their own request. `null` for any other status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_reason: Option<PartnerReferralRequestStatusReason>,
    /// When the request last changed, as an ISO 8601 timestamp.
    #[serde(default)]
    pub updated_at: String,
    /// The user an attribution request was sent to. Deprecated: requests to a user have ended. Always `null`.
    /// DEPRECATED: No longer populated. Always null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<UserSummary>,
}

impl PartnerReferralRequest {
    pub fn builder() -> PartnerReferralRequestBuilder {
        <PartnerReferralRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PartnerReferralRequestBuilder {
    account: Option<StorefrontAccount>,
    authorized_user_id: Option<String>,
    code: Option<String>,
    created_at: Option<String>,
    expires_at: Option<String>,
    id: Option<String>,
    lead: Option<PartnerReferralRequestLead>,
    max_redemptions: Option<i64>,
    member_id: Option<String>,
    message: Option<String>,
    name: Option<String>,
    partner: Option<UserSummary>,
    referring_account: Option<AccountSummary>,
    request_type: Option<PartnerReferralRequestRequestType>,
    rewards: Option<Vec<PartnerReferralReward>>,
    status: Option<PartnerReferralRequestStatus>,
    status_reason: Option<PartnerReferralRequestStatusReason>,
    updated_at: Option<String>,
    user: Option<UserSummary>,
}

impl PartnerReferralRequestBuilder {
    pub fn account(mut self, value: StorefrontAccount) -> Self {
        self.account = Some(value);
        self
    }

    pub fn authorized_user_id(mut self, value: impl Into<String>) -> Self {
        self.authorized_user_id = Some(value.into());
        self
    }

    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn expires_at(mut self, value: impl Into<String>) -> Self {
        self.expires_at = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn lead(mut self, value: PartnerReferralRequestLead) -> Self {
        self.lead = Some(value);
        self
    }

    pub fn max_redemptions(mut self, value: i64) -> Self {
        self.max_redemptions = Some(value);
        self
    }

    pub fn member_id(mut self, value: impl Into<String>) -> Self {
        self.member_id = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn partner(mut self, value: UserSummary) -> Self {
        self.partner = Some(value);
        self
    }

    pub fn referring_account(mut self, value: AccountSummary) -> Self {
        self.referring_account = Some(value);
        self
    }

    pub fn request_type(mut self, value: PartnerReferralRequestRequestType) -> Self {
        self.request_type = Some(value);
        self
    }

    pub fn rewards(mut self, value: Vec<PartnerReferralReward>) -> Self {
        self.rewards = Some(value);
        self
    }

    pub fn status(mut self, value: PartnerReferralRequestStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn status_reason(mut self, value: PartnerReferralRequestStatusReason) -> Self {
        self.status_reason = Some(value);
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    pub fn user(mut self, value: UserSummary) -> Self {
        self.user = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PartnerReferralRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_at`](PartnerReferralRequestBuilder::created_at)
    /// - [`id`](PartnerReferralRequestBuilder::id)
    /// - [`partner`](PartnerReferralRequestBuilder::partner)
    /// - [`request_type`](PartnerReferralRequestBuilder::request_type)
    /// - [`rewards`](PartnerReferralRequestBuilder::rewards)
    /// - [`updated_at`](PartnerReferralRequestBuilder::updated_at)
    pub fn build(self) -> Result<PartnerReferralRequest, BuildError> {
        Ok(PartnerReferralRequest {
            account: self.account,
            authorized_user_id: self.authorized_user_id,
            code: self.code,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            expires_at: self.expires_at,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            lead: self.lead,
            max_redemptions: self.max_redemptions,
            member_id: self.member_id,
            message: self.message,
            name: self.name,
            partner: self
                .partner
                .ok_or_else(|| BuildError::missing_field("partner"))?,
            referring_account: self.referring_account,
            request_type: self
                .request_type
                .ok_or_else(|| BuildError::missing_field("request_type"))?,
            rewards: self
                .rewards
                .ok_or_else(|| BuildError::missing_field("rewards"))?,
            status: self.status,
            status_reason: self.status_reason,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
            user: self.user,
        })
    }
}
