pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserPreferences {
    /// Whether the user has dismissed the first-time bounty worker onboarding. Set to `false` to show it again.
    #[serde(default)]
    pub bounty_worker_onboarding_dismissed: bool,
    /// Whether incoming funds, including pending balance, are automatically moved to the user's personal cards balance. `false` when the user has no cards balance.
    #[serde(default)]
    pub cards_auto_top_up: bool,
    /// First message that each new lead receives from the user as a Whop partner. `null` when Whop sends its standard message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partner_lead_message: Option<String>,
    /// Whether to show the whops the user joined on their profile.
    #[serde(default)]
    pub show_joined_whops: bool,
    /// Whether other people can see the user's Whop Level. Set to `false` to hide it.
    #[serde(default)]
    pub show_level: bool,
    /// Whether to show the user's location on their profile.
    #[serde(default)]
    pub show_location: bool,
    /// Whether to show the whops the user owns on their profile.
    #[serde(default)]
    pub show_owned_whops: bool,
    /// Whether to show the user's ranking on their profile.
    #[serde(default)]
    pub show_user_ranking: bool,
    /// Whether the user has accepted Whop's terms and policies. `false` until recorded via `PATCH` with `terms_accepted: true`.
    #[serde(default)]
    pub terms_accepted: bool,
    /// When the user most recently accepted Whop's terms and policies, as an ISO 8601 timestamp. `null` until accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terms_accepted_at: Option<String>,
}

impl UserPreferences {
    pub fn builder() -> UserPreferencesBuilder {
        <UserPreferencesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserPreferencesBuilder {
    bounty_worker_onboarding_dismissed: Option<bool>,
    cards_auto_top_up: Option<bool>,
    partner_lead_message: Option<String>,
    show_joined_whops: Option<bool>,
    show_level: Option<bool>,
    show_location: Option<bool>,
    show_owned_whops: Option<bool>,
    show_user_ranking: Option<bool>,
    terms_accepted: Option<bool>,
    terms_accepted_at: Option<String>,
}

impl UserPreferencesBuilder {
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

    pub fn terms_accepted_at(mut self, value: impl Into<String>) -> Self {
        self.terms_accepted_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UserPreferences`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bounty_worker_onboarding_dismissed`](UserPreferencesBuilder::bounty_worker_onboarding_dismissed)
    /// - [`cards_auto_top_up`](UserPreferencesBuilder::cards_auto_top_up)
    /// - [`show_joined_whops`](UserPreferencesBuilder::show_joined_whops)
    /// - [`show_level`](UserPreferencesBuilder::show_level)
    /// - [`show_location`](UserPreferencesBuilder::show_location)
    /// - [`show_owned_whops`](UserPreferencesBuilder::show_owned_whops)
    /// - [`show_user_ranking`](UserPreferencesBuilder::show_user_ranking)
    /// - [`terms_accepted`](UserPreferencesBuilder::terms_accepted)
    pub fn build(self) -> Result<UserPreferences, BuildError> {
        Ok(UserPreferences {
            bounty_worker_onboarding_dismissed: self
                .bounty_worker_onboarding_dismissed
                .ok_or_else(|| BuildError::missing_field("bounty_worker_onboarding_dismissed"))?,
            cards_auto_top_up: self
                .cards_auto_top_up
                .ok_or_else(|| BuildError::missing_field("cards_auto_top_up"))?,
            partner_lead_message: self.partner_lead_message,
            show_joined_whops: self
                .show_joined_whops
                .ok_or_else(|| BuildError::missing_field("show_joined_whops"))?,
            show_level: self
                .show_level
                .ok_or_else(|| BuildError::missing_field("show_level"))?,
            show_location: self
                .show_location
                .ok_or_else(|| BuildError::missing_field("show_location"))?,
            show_owned_whops: self
                .show_owned_whops
                .ok_or_else(|| BuildError::missing_field("show_owned_whops"))?,
            show_user_ranking: self
                .show_user_ranking
                .ok_or_else(|| BuildError::missing_field("show_user_ranking"))?,
            terms_accepted: self
                .terms_accepted
                .ok_or_else(|| BuildError::missing_field("terms_accepted"))?,
            terms_accepted_at: self.terms_accepted_at,
        })
    }
}
