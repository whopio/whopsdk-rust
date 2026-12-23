pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteAuthorizedRolesResponse {
    /// Always `true`: the role was deleted.
    #[serde(default)]
    pub deleted: bool,
    /// The ID of the deleted role, prefixed `aurl_`.
    #[serde(default)]
    pub id: String,
}

impl DeleteAuthorizedRolesResponse {
    pub fn builder() -> DeleteAuthorizedRolesResponseBuilder {
        <DeleteAuthorizedRolesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteAuthorizedRolesResponseBuilder {
    deleted: Option<bool>,
    id: Option<String>,
}

impl DeleteAuthorizedRolesResponseBuilder {
    pub fn deleted(mut self, value: bool) -> Self {
        self.deleted = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeleteAuthorizedRolesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deleted`](DeleteAuthorizedRolesResponseBuilder::deleted)
    /// - [`id`](DeleteAuthorizedRolesResponseBuilder::id)
    pub fn build(self) -> Result<DeleteAuthorizedRolesResponse, BuildError> {
        Ok(DeleteAuthorizedRolesResponse {
            deleted: self
                .deleted
                .ok_or_else(|| BuildError::missing_field("deleted"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
