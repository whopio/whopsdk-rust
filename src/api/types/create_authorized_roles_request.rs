pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateAuthorizedRolesRequest {
    /// The account that owns the role, prefixed `biz_`.
    #[serde(default)]
    pub account_id: String,
    /// Custom role name. Lowercase letters, numbers, underscores, and hyphens, at most 100 characters, unique within the account. Uppercase letters are saved in lowercase, and a deleted role's name stays taken.
    #[serde(default)]
    pub name: String,
    /// The role's permissions.
    #[serde(default)]
    pub permissions: CreateAuthorizedRolesRequestPermissions,
}

impl CreateAuthorizedRolesRequest {
    pub fn builder() -> CreateAuthorizedRolesRequestBuilder {
        <CreateAuthorizedRolesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateAuthorizedRolesRequestBuilder {
    account_id: Option<String>,
    name: Option<String>,
    permissions: Option<CreateAuthorizedRolesRequestPermissions>,
}

impl CreateAuthorizedRolesRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn permissions(mut self, value: CreateAuthorizedRolesRequestPermissions) -> Self {
        self.permissions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateAuthorizedRolesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](CreateAuthorizedRolesRequestBuilder::account_id)
    /// - [`name`](CreateAuthorizedRolesRequestBuilder::name)
    /// - [`permissions`](CreateAuthorizedRolesRequestBuilder::permissions)
    pub fn build(self) -> Result<CreateAuthorizedRolesRequest, BuildError> {
        Ok(CreateAuthorizedRolesRequest {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            permissions: self
                .permissions
                .ok_or_else(|| BuildError::missing_field("permissions"))?,
        })
    }
}
