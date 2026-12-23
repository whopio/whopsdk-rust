pub use crate::prelude::*;

/// The role's permissions, replacing its current ones.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateAuthorizedRolesRequestPermissions {
    /// The role's permission statements, at most 100. Required unless `system_role` is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statements: Option<Vec<UpdateAuthorizedRolesRequestPermissionsStatementsItem>>,
    /// System role whose permissions the role also has, on top of `statements`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_role: Option<UpdateAuthorizedRolesRequestPermissionsSystemRole>,
}

impl UpdateAuthorizedRolesRequestPermissions {
    pub fn builder() -> UpdateAuthorizedRolesRequestPermissionsBuilder {
        <UpdateAuthorizedRolesRequestPermissionsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAuthorizedRolesRequestPermissionsBuilder {
    statements: Option<Vec<UpdateAuthorizedRolesRequestPermissionsStatementsItem>>,
    system_role: Option<UpdateAuthorizedRolesRequestPermissionsSystemRole>,
}

impl UpdateAuthorizedRolesRequestPermissionsBuilder {
    pub fn statements(
        mut self,
        value: Vec<UpdateAuthorizedRolesRequestPermissionsStatementsItem>,
    ) -> Self {
        self.statements = Some(value);
        self
    }

    pub fn system_role(mut self, value: UpdateAuthorizedRolesRequestPermissionsSystemRole) -> Self {
        self.system_role = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAuthorizedRolesRequestPermissions`].
    pub fn build(self) -> Result<UpdateAuthorizedRolesRequestPermissions, BuildError> {
        Ok(UpdateAuthorizedRolesRequestPermissions {
            statements: self.statements,
            system_role: self.system_role,
        })
    }
}
