pub use crate::prelude::*;

/// Connects the account's Aimerce shop with an API key and turns on the Aimerce tracking pixel. Requires the `company:manage_checkout` scope instead of `social_account:create`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateAimerceExternalAccount {
    /// The account ID, prefixed `biz_`. For an account-scoped API key, omit this field to use its account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// The account's Aimerce API key. Whop checks the key with Aimerce before connecting and never returns it. Connecting again replaces the saved key.
    #[serde(default)]
    pub api_key: String,
}

impl CreateAimerceExternalAccount {
    pub fn builder() -> CreateAimerceExternalAccountBuilder {
        <CreateAimerceExternalAccountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateAimerceExternalAccountBuilder {
    account_id: Option<String>,
    api_key: Option<String>,
}

impl CreateAimerceExternalAccountBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn api_key(mut self, value: impl Into<String>) -> Self {
        self.api_key = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateAimerceExternalAccount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`api_key`](CreateAimerceExternalAccountBuilder::api_key)
    pub fn build(self) -> Result<CreateAimerceExternalAccount, BuildError> {
        Ok(CreateAimerceExternalAccount {
            account_id: self.account_id,
            api_key: self
                .api_key
                .ok_or_else(|| BuildError::missing_field("api_key"))?,
        })
    }
}
