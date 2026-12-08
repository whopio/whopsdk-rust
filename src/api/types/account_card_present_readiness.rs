pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AccountCardPresentReadiness {
    /// The Tap to Pay platform this entry is for.
    pub platform: AccountCardPresentReadinessPlatform,
    /// Whether the account can collect in-person payments on this platform. `active`: the account can collect. `needs_onboarding`: the account is eligible but Tap to Pay is off. Turn it on with `card_present_enabled` in the account preferences. `pending`: Tap to Pay is on and Whop is still enabling card payments on the account. `unsupported`: the country, the account state, or the payment account does not allow it.
    pub status: AccountCardPresentReadinessStatus,
    #[serde(default)]
    pub supported_countries: Vec<String>,
}

impl AccountCardPresentReadiness {
    pub fn builder() -> AccountCardPresentReadinessBuilder {
        <AccountCardPresentReadinessBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AccountCardPresentReadinessBuilder {
    platform: Option<AccountCardPresentReadinessPlatform>,
    status: Option<AccountCardPresentReadinessStatus>,
    supported_countries: Option<Vec<String>>,
}

impl AccountCardPresentReadinessBuilder {
    pub fn platform(mut self, value: AccountCardPresentReadinessPlatform) -> Self {
        self.platform = Some(value);
        self
    }

    pub fn status(mut self, value: AccountCardPresentReadinessStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn supported_countries(mut self, value: Vec<String>) -> Self {
        self.supported_countries = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AccountCardPresentReadiness`].
    /// This method will fail if any of the following fields are not set:
    /// - [`platform`](AccountCardPresentReadinessBuilder::platform)
    /// - [`status`](AccountCardPresentReadinessBuilder::status)
    /// - [`supported_countries`](AccountCardPresentReadinessBuilder::supported_countries)
    pub fn build(self) -> Result<AccountCardPresentReadiness, BuildError> {
        Ok(AccountCardPresentReadiness {
            platform: self
                .platform
                .ok_or_else(|| BuildError::missing_field("platform"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            supported_countries: self
                .supported_countries
                .ok_or_else(|| BuildError::missing_field("supported_countries"))?,
        })
    }
}
