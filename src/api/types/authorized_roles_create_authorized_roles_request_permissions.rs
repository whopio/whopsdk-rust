pub use crate::prelude::*;

/// The role's permissions.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateAuthorizedRolesRequestPermissions {
    /// The role's permission statements, at most 100. Required unless `system_role` is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statements: Option<Vec<CreateAuthorizedRolesRequestPermissionsStatementsItem>>,
    /// System role whose permissions the role also has, on top of `statements`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_role: Option<CreateAuthorizedRolesRequestPermissionsSystemRole>,
}

impl CreateAuthorizedRolesRequestPermissions {
    pub fn builder() -> CreateAuthorizedRolesRequestPermissionsBuilder {
        <CreateAuthorizedRolesRequestPermissionsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateAuthorizedRolesRequestPermissionsBuilder {
    statements: Option<Vec<CreateAuthorizedRolesRequestPermissionsStatementsItem>>,
    system_role: Option<CreateAuthorizedRolesRequestPermissionsSystemRole>,
}

impl CreateAuthorizedRolesRequestPermissionsBuilder {
    pub fn statements(
        mut self,
        value: Vec<CreateAuthorizedRolesRequestPermissionsStatementsItem>,
    ) -> Self {
        self.statements = Some(value);
        self
    }

    pub fn system_role(mut self, value: CreateAuthorizedRolesRequestPermissionsSystemRole) -> Self {
        self.system_role = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateAuthorizedRolesRequestPermissions`].
    pub fn build(self) -> Result<CreateAuthorizedRolesRequestPermissions, BuildError> {
        Ok(CreateAuthorizedRolesRequestPermissions {
            statements: self.statements,
            system_role: self.system_role,
        })
    }
}
