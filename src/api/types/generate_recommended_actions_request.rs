pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GenerateRecommendedActionsRequest {
    /// The account to generate new actions for, prefixed `biz_`.
    #[serde(default)]
    pub account_id: String,
    /// Why the account wants new actions, at most 500 characters. The new ones are generated considering it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
}

impl GenerateRecommendedActionsRequest {
    pub fn builder() -> GenerateRecommendedActionsRequestBuilder {
        <GenerateRecommendedActionsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GenerateRecommendedActionsRequestBuilder {
    account_id: Option<String>,
    prompt: Option<String>,
}

impl GenerateRecommendedActionsRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn prompt(mut self, value: impl Into<String>) -> Self {
        self.prompt = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GenerateRecommendedActionsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](GenerateRecommendedActionsRequestBuilder::account_id)
    pub fn build(self) -> Result<GenerateRecommendedActionsRequest, BuildError> {
        Ok(GenerateRecommendedActionsRequest {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            prompt: self.prompt,
        })
    }
}
