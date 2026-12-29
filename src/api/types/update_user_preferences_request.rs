pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateUserPreferencesRequest {
    /// Whether the user has dismissed the first-time bounty worker onboarding. Set to `false` to show it again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bounty_worker_onboarding_dismissed: Option<bool>,
    /// Whether incoming funds, including pending balance, are automatically moved to the user's personal cards balance. Requires a cards balance and the `payout:account:update` permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cards_auto_top_up: Option<bool>,
    /// First message that each new lead receives from the user as a Whop partner. Use `null` to send Whop's standard message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partner_lead_message: Option<String>,
    /// Whether to show the whops the user joined on their profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_joined_whops: Option<bool>,
    /// Whether other people can see the user's Whop Level. Set to `false` to hide it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_level: Option<bool>,
    /// Whether to show the user's location on their profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_location: Option<bool>,
    /// Whether to show the whops the user owns on their profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_owned_whops: Option<bool>,
    /// Whether to show the user's ranking on their profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_user_ranking: Option<bool>,
    /// Records the user's acceptance of Whop's terms and policies. Only `true` is accepted — the server stamps `terms_accepted_at` and acceptance cannot be withdrawn here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terms_accepted: Option<bool>,
}

impl UpdateUserPreferencesRequest {
    pub fn builder() -> UpdateUserPreferencesRequestBuilder {
        <UpdateUserPreferencesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateUserPreferencesRequestBuilder {
    bounty_worker_onboarding_dismissed: Option<bool>,
    cards_auto_top_up: Option<bool>,
    partner_lead_message: Option<String>,
    show_joined_whops: Option<bool>,
    show_level: Option<bool>,
    show_location: Option<bool>,
    show_owned_whops: Option<bool>,
    show_user_ranking: Option<bool>,
    terms_accepted: Option<bool>,
}

impl UpdateUserPreferencesRequestBuilder {
    pub fn bounty_worker_onboarding_dismissed(mut self, value: bool) -> Self {
        self.bounty_worker_onboarding_dismissed = Some(value);
        self
    }

    pub fn cards_auto_top_up(mut self, value: bool) -> Self {
        self.cards_auto_top_up = Some(value);
        self
    }

    pub fn partner_lead_message(mut self, value: impl Into<String>) -> Self {
        self.partner_lead_message = Some(value.into());
        self
    }

    pub fn show_joined_whops(mut self, value: bool) -> Self {
        self.show_joined_whops = Some(value);
        self
    }

    pub fn show_level(mut self, value: bool) -> Self {
        self.show_level = Some(value);
        self
    }

    pub fn show_location(mut self, value: bool) -> Self {
        self.show_location = Some(value);
        self
    }

    pub fn show_owned_whops(mut self, value: bool) -> Self {
        self.show_owned_whops = Some(value);
        self
    }

    pub fn show_user_ranking(mut self, value: bool) -> Self {
        self.show_user_ranking = Some(value);
        self
    }

    pub fn terms_accepted(mut self, value: bool) -> Self {
        self.terms_accepted = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateUserPreferencesRequest`].
    pub fn build(self) -> Result<UpdateUserPreferencesRequest, BuildError> {
        Ok(UpdateUserPreferencesRequest {
            bounty_worker_onboarding_dismissed: self.bounty_worker_onboarding_dismissed,
            cards_auto_top_up: self.cards_auto_top_up,
            partner_lead_message: self.partner_lead_message,
            show_joined_whops: self.show_joined_whops,
            show_level: self.show_level,
            show_location: self.show_location,
            show_owned_whops: self.show_owned_whops,
            show_user_ranking: self.show_user_ranking,
            terms_accepted: self.terms_accepted,
        })
    }
}
