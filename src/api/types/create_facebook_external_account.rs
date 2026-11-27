pub use crate::prelude::*;

/// Whop no longer creates Facebook pages, so this returns a `facebook_page_provisioning_retired` error.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateFacebookExternalAccount {
    /// The account ID, prefixed `biz_`. For an account-scoped API key, omit this field to use its account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
}

impl CreateFacebookExternalAccount {
    pub fn builder() -> CreateFacebookExternalAccountBuilder {
        <CreateFacebookExternalAccountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateFacebookExternalAccountBuilder {
    account_id: Option<String>,
}

impl CreateFacebookExternalAccountBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateFacebookExternalAccount`].
    pub fn build(self) -> Result<CreateFacebookExternalAccount, BuildError> {
        Ok(CreateFacebookExternalAccount {
            account_id: self.account_id,
        })
    }
}
