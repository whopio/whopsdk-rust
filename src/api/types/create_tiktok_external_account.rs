pub use crate::prelude::*;

/// Starts provisioning a Whop-managed TikTok account. Set the account's `logo` with [Update Account](/api-reference/accounts/update-account) before you call this endpoint. Whop returns an `id` you can use immediately. The rest of the profile appears after provisioning.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateTiktokExternalAccount {
    /// The account ID, prefixed `biz_`. For an account-scoped API key, omit this field to use its account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
}

impl CreateTiktokExternalAccount {
    pub fn builder() -> CreateTiktokExternalAccountBuilder {
        <CreateTiktokExternalAccountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateTiktokExternalAccountBuilder {
    account_id: Option<String>,
}

impl CreateTiktokExternalAccountBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateTiktokExternalAccount`].
    pub fn build(self) -> Result<CreateTiktokExternalAccount, BuildError> {
        Ok(CreateTiktokExternalAccount {
            account_id: self.account_id,
        })
    }
}
