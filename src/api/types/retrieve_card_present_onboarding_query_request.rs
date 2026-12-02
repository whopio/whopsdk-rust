pub use crate::prelude::*;

/// Query parameters for retrieveCardPresentOnboarding
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RetrieveCardPresentOnboardingQueryRequest {
    /// The account (`biz_`) to answer for. Defaults to the caller's own account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// The Tap to Pay platform to answer for.
    pub platform: RetrieveCardPresentOnboardingPaymentMethodTypesRequestPlatform,
}

impl RetrieveCardPresentOnboardingQueryRequest {
    pub fn builder() -> RetrieveCardPresentOnboardingQueryRequestBuilder {
        <RetrieveCardPresentOnboardingQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveCardPresentOnboardingQueryRequestBuilder {
    account_id: Option<String>,
    platform: Option<RetrieveCardPresentOnboardingPaymentMethodTypesRequestPlatform>,
}

impl RetrieveCardPresentOnboardingQueryRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn platform(
        mut self,
        value: RetrieveCardPresentOnboardingPaymentMethodTypesRequestPlatform,
    ) -> Self {
        self.platform = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RetrieveCardPresentOnboardingQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`platform`](RetrieveCardPresentOnboardingQueryRequestBuilder::platform)
    pub fn build(self) -> Result<RetrieveCardPresentOnboardingQueryRequest, BuildError> {
        Ok(RetrieveCardPresentOnboardingQueryRequest {
            account_id: self.account_id,
            platform: self
                .platform
                .ok_or_else(|| BuildError::missing_field("platform"))?,
        })
    }
}
