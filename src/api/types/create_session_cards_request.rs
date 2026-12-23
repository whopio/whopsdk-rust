pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateSessionCardsRequest {
    /// The owning account ID: a biz_ identifier for a business, or a user_ identifier for a personal account. Provide this or user_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// The nonce of a Basis Theory session that your Elements client created.
    #[serde(default)]
    pub nonce: String,
    /// The owning user ID (a user_ identifier). Provide this or account_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

impl CreateSessionCardsRequest {
    pub fn builder() -> CreateSessionCardsRequestBuilder {
        <CreateSessionCardsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSessionCardsRequestBuilder {
    account_id: Option<String>,
    nonce: Option<String>,
    user_id: Option<String>,
}

impl CreateSessionCardsRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn nonce(mut self, value: impl Into<String>) -> Self {
        self.nonce = Some(value.into());
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateSessionCardsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`nonce`](CreateSessionCardsRequestBuilder::nonce)
    pub fn build(self) -> Result<CreateSessionCardsRequest, BuildError> {
        Ok(CreateSessionCardsRequest {
            account_id: self.account_id,
            nonce: self
                .nonce
                .ok_or_else(|| BuildError::missing_field("nonce"))?,
            user_id: self.user_id,
        })
    }
}
