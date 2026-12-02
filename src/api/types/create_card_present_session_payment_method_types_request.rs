pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateCardPresentSessionPaymentMethodTypesRequest {
    /// The account (`biz_`) the device collects for. The caller must hold `payment:charge` on it.
    #[serde(default)]
    pub account_id: String,
    /// The platform the reader runs on. Tap to Pay is offered in different countries on each platform, so Whop checks the account against the named one.
    pub platform: CreateCardPresentSessionPaymentMethodTypesRequestPlatform,
}

impl CreateCardPresentSessionPaymentMethodTypesRequest {
    pub fn builder() -> CreateCardPresentSessionPaymentMethodTypesRequestBuilder {
        <CreateCardPresentSessionPaymentMethodTypesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCardPresentSessionPaymentMethodTypesRequestBuilder {
    account_id: Option<String>,
    platform: Option<CreateCardPresentSessionPaymentMethodTypesRequestPlatform>,
}

impl CreateCardPresentSessionPaymentMethodTypesRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn platform(
        mut self,
        value: CreateCardPresentSessionPaymentMethodTypesRequestPlatform,
    ) -> Self {
        self.platform = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateCardPresentSessionPaymentMethodTypesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](CreateCardPresentSessionPaymentMethodTypesRequestBuilder::account_id)
    /// - [`platform`](CreateCardPresentSessionPaymentMethodTypesRequestBuilder::platform)
    pub fn build(self) -> Result<CreateCardPresentSessionPaymentMethodTypesRequest, BuildError> {
        Ok(CreateCardPresentSessionPaymentMethodTypesRequest {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            platform: self
                .platform
                .ok_or_else(|| BuildError::missing_field("platform"))?,
        })
    }
}
