pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RequestCardPresentOnboardingPaymentMethodTypesRequest {
    /// The account (`biz_`) to onboard. Defaults to the caller's own account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// The Tap to Pay platform to answer for.
    pub platform: RequestCardPresentOnboardingPaymentMethodTypesRequestPlatform,
}

impl RequestCardPresentOnboardingPaymentMethodTypesRequest {
    pub fn builder() -> RequestCardPresentOnboardingPaymentMethodTypesRequestBuilder {
        <RequestCardPresentOnboardingPaymentMethodTypesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RequestCardPresentOnboardingPaymentMethodTypesRequestBuilder {
    account_id: Option<String>,
    platform: Option<RequestCardPresentOnboardingPaymentMethodTypesRequestPlatform>,
}

impl RequestCardPresentOnboardingPaymentMethodTypesRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn platform(
        mut self,
        value: RequestCardPresentOnboardingPaymentMethodTypesRequestPlatform,
    ) -> Self {
        self.platform = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RequestCardPresentOnboardingPaymentMethodTypesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`platform`](RequestCardPresentOnboardingPaymentMethodTypesRequestBuilder::platform)
    pub fn build(
        self,
    ) -> Result<RequestCardPresentOnboardingPaymentMethodTypesRequest, BuildError> {
        Ok(RequestCardPresentOnboardingPaymentMethodTypesRequest {
            account_id: self.account_id,
            platform: self
                .platform
                .ok_or_else(|| BuildError::missing_field("platform"))?,
        })
    }
}
