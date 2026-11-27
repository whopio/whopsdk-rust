pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AppealAdsRequest {
    /// How to review the ad again. `website` reviews it against its website as it is now.
    pub r#type: AppealAdsRequestType,
}

impl AppealAdsRequest {
    pub fn builder() -> AppealAdsRequestBuilder {
        <AppealAdsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AppealAdsRequestBuilder {
    r#type: Option<AppealAdsRequestType>,
}

impl AppealAdsRequestBuilder {
    pub fn r#type(mut self, value: AppealAdsRequestType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AppealAdsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](AppealAdsRequestBuilder::r#type)
    pub fn build(self) -> Result<AppealAdsRequest, BuildError> {
        Ok(AppealAdsRequest {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
