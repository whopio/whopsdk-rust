pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateAuthorizedRolesRequest {
    /// Custom role name. Lowercase letters, numbers, underscores, and hyphens, at most 100 characters, unique within the account. Uppercase letters are saved in lowercase, and a deleted role's name stays taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The role's permissions, replacing its current ones.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<UpdateAuthorizedRolesRequestPermissions>,
}

impl UpdateAuthorizedRolesRequest {
    pub fn builder() -> UpdateAuthorizedRolesRequestBuilder {
        <UpdateAuthorizedRolesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAuthorizedRolesRequestBuilder {
    name: Option<String>,
    permissions: Option<UpdateAuthorizedRolesRequestPermissions>,
}

impl UpdateAuthorizedRolesRequestBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn permissions(mut self, value: UpdateAuthorizedRolesRequestPermissions) -> Self {
        self.permissions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAuthorizedRolesRequest`].
    pub fn build(self) -> Result<UpdateAuthorizedRolesRequest, BuildError> {
        Ok(UpdateAuthorizedRolesRequest {
            name: self.name,
            permissions: self.permissions,
        })
    }
}
