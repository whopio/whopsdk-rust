pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AuthorizedRole {
    /// The account that owns the role, prefixed `biz_`.
    #[serde(default)]
    pub account_id: String,
    /// When the role was created, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// Custom role ID, prefixed `aurl_`.
    #[serde(default)]
    pub id: String,
    /// Custom role name.
    #[serde(default)]
    pub name: String,
    /// The role's permissions.
    #[serde(default)]
    pub permissions: AuthorizedRolePermissions,
    /// When the role was last updated, as an ISO 8601 timestamp.
    #[serde(default)]
    pub updated_at: String,
}

impl AuthorizedRole {
    pub fn builder() -> AuthorizedRoleBuilder {
        <AuthorizedRoleBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuthorizedRoleBuilder {
    account_id: Option<String>,
    created_at: Option<String>,
    id: Option<String>,
    name: Option<String>,
    permissions: Option<AuthorizedRolePermissions>,
    updated_at: Option<String>,
}

impl AuthorizedRoleBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn permissions(mut self, value: AuthorizedRolePermissions) -> Self {
        self.permissions = Some(value);
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AuthorizedRole`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](AuthorizedRoleBuilder::account_id)
    /// - [`created_at`](AuthorizedRoleBuilder::created_at)
    /// - [`id`](AuthorizedRoleBuilder::id)
    /// - [`name`](AuthorizedRoleBuilder::name)
    /// - [`permissions`](AuthorizedRoleBuilder::permissions)
    /// - [`updated_at`](AuthorizedRoleBuilder::updated_at)
    pub fn build(self) -> Result<AuthorizedRole, BuildError> {
        Ok(AuthorizedRole {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            permissions: self
                .permissions
                .ok_or_else(|| BuildError::missing_field("permissions"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
        })
    }
}
