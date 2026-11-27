pub use crate::prelude::*;

/// Connects the account's existing Klaviyo account with a private API key.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateKlaviyoExternalAccount {
    /// The account ID, prefixed `biz_`. For an account-scoped API key, omit this field to use its account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// A private Klaviyo API key with read access to Accounts. Whop checks the key with Klaviyo before connecting and never returns it. Connecting again replaces the saved key.
    #[serde(default)]
    pub api_key: String,
}

impl CreateKlaviyoExternalAccount {
    pub fn builder() -> CreateKlaviyoExternalAccountBuilder {
        <CreateKlaviyoExternalAccountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateKlaviyoExternalAccountBuilder {
    account_id: Option<String>,
    api_key: Option<String>,
}

impl CreateKlaviyoExternalAccountBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn api_key(mut self, value: impl Into<String>) -> Self {
        self.api_key = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateKlaviyoExternalAccount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`api_key`](CreateKlaviyoExternalAccountBuilder::api_key)
    pub fn build(self) -> Result<CreateKlaviyoExternalAccount, BuildError> {
        Ok(CreateKlaviyoExternalAccount {
            account_id: self.account_id,
            api_key: self
                .api_key
                .ok_or_else(|| BuildError::missing_field("api_key"))?,
        })
    }
}
