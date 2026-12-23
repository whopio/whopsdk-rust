pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AuthorizedRolePermissions {
    #[serde(default)]
    pub statements: Vec<PermissionStatement>,
    /// System role whose permissions the role also has, on top of `statements`, or `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_role: Option<AuthorizedRolePermissionsSystemRole>,
}

impl AuthorizedRolePermissions {
    pub fn builder() -> AuthorizedRolePermissionsBuilder {
        <AuthorizedRolePermissionsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuthorizedRolePermissionsBuilder {
    statements: Option<Vec<PermissionStatement>>,
    system_role: Option<AuthorizedRolePermissionsSystemRole>,
}

impl AuthorizedRolePermissionsBuilder {
    pub fn statements(mut self, value: Vec<PermissionStatement>) -> Self {
        self.statements = Some(value);
        self
    }

    pub fn system_role(mut self, value: AuthorizedRolePermissionsSystemRole) -> Self {
        self.system_role = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AuthorizedRolePermissions`].
    /// This method will fail if any of the following fields are not set:
    /// - [`statements`](AuthorizedRolePermissionsBuilder::statements)
    pub fn build(self) -> Result<AuthorizedRolePermissions, BuildError> {
        Ok(AuthorizedRolePermissions {
            statements: self
                .statements
                .ok_or_else(|| BuildError::missing_field("statements"))?,
            system_role: self.system_role,
        })
    }
}
