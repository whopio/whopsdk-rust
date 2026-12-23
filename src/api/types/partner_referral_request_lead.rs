pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PartnerReferralRequestLead {
    /// The business type Whop classified the business into, the same value as the account's `business_type`, such as `education`. `null` until the business is classified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_type: Option<String>,
    /// The business's country as a two-letter ISO 3166-1 code, such as `us`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// The industry type Whop classified the business into, the same one the account's `industry_type` names. `null` until the business is classified, or when no industry type fits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry_type: Option<IndustryTypeReference>,
    /// Newest message between the partner and the business owner since the partner received the lead. Present when `include_last_message` is `true`. `null` when neither has written since then, or when the caller cannot read the chat.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_message: Option<ChatMessage>,
    /// The platform the owner said they are moving from, such as `stripe`, or `none`. `null` when the form did not ask.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migrating_from: Option<String>,
    /// The business owner. A partner messages them with this user's ID.
    #[serde(default)]
    pub owner: UserSummary,
    /// The business owner's email address. `null` until the partner accepts the offer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_email: Option<String>,
    /// The business owner's phone number in E.164 format, such as `+14155552671`. `null` until the partner accepts the offer, or when the owner gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_phone: Option<String>,
    /// The revenue range the owner picked at signup, such as `0-50k` or `50-250k`. `null` when they skipped it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revenue_band: Option<String>,
    #[serde(default)]
    pub setup_steps: Vec<PartnerReferralRequestLeadSetupStep>,
    /// When the business was created, as an ISO 8601 timestamp.
    #[serde(default)]
    pub signed_up_at: String,
    /// The business's website. When the owner typed none but signed up with a company email address, that address's domain, such as `acme.com`. `null` when it has neither.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}

impl PartnerReferralRequestLead {
    pub fn builder() -> PartnerReferralRequestLeadBuilder {
        <PartnerReferralRequestLeadBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PartnerReferralRequestLeadBuilder {
    business_type: Option<String>,
    country: Option<String>,
    industry_type: Option<IndustryTypeReference>,
    last_message: Option<ChatMessage>,
    migrating_from: Option<String>,
    owner: Option<UserSummary>,
    owner_email: Option<String>,
    owner_phone: Option<String>,
    revenue_band: Option<String>,
    setup_steps: Option<Vec<PartnerReferralRequestLeadSetupStep>>,
    signed_up_at: Option<String>,
    website: Option<String>,
}

impl PartnerReferralRequestLeadBuilder {
    pub fn business_type(mut self, value: impl Into<String>) -> Self {
        self.business_type = Some(value.into());
        self
    }

    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn industry_type(mut self, value: IndustryTypeReference) -> Self {
        self.industry_type = Some(value);
        self
    }

    pub fn last_message(mut self, value: ChatMessage) -> Self {
        self.last_message = Some(value);
        self
    }

    pub fn migrating_from(mut self, value: impl Into<String>) -> Self {
        self.migrating_from = Some(value.into());
        self
    }

    pub fn owner(mut self, value: UserSummary) -> Self {
        self.owner = Some(value);
        self
    }

    pub fn owner_email(mut self, value: impl Into<String>) -> Self {
        self.owner_email = Some(value.into());
        self
    }

    pub fn owner_phone(mut self, value: impl Into<String>) -> Self {
        self.owner_phone = Some(value.into());
        self
    }

    pub fn revenue_band(mut self, value: impl Into<String>) -> Self {
        self.revenue_band = Some(value.into());
        self
    }

    pub fn setup_steps(mut self, value: Vec<PartnerReferralRequestLeadSetupStep>) -> Self {
        self.setup_steps = Some(value);
        self
    }

    pub fn signed_up_at(mut self, value: impl Into<String>) -> Self {
        self.signed_up_at = Some(value.into());
        self
    }

    pub fn website(mut self, value: impl Into<String>) -> Self {
        self.website = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PartnerReferralRequestLead`].
    /// This method will fail if any of the following fields are not set:
    /// - [`owner`](PartnerReferralRequestLeadBuilder::owner)
    /// - [`setup_steps`](PartnerReferralRequestLeadBuilder::setup_steps)
    /// - [`signed_up_at`](PartnerReferralRequestLeadBuilder::signed_up_at)
    pub fn build(self) -> Result<PartnerReferralRequestLead, BuildError> {
        Ok(PartnerReferralRequestLead {
            business_type: self.business_type,
            country: self.country,
            industry_type: self.industry_type,
            last_message: self.last_message,
            migrating_from: self.migrating_from,
            owner: self
                .owner
                .ok_or_else(|| BuildError::missing_field("owner"))?,
            owner_email: self.owner_email,
            owner_phone: self.owner_phone,
            revenue_band: self.revenue_band,
            setup_steps: self
                .setup_steps
                .ok_or_else(|| BuildError::missing_field("setup_steps"))?,
            signed_up_at: self
                .signed_up_at
                .ok_or_else(|| BuildError::missing_field("signed_up_at"))?,
            website: self.website,
        })
    }
}
