pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteOidcTrustsResponse {
    /// Always `true`: the trust was deleted.
    #[serde(default)]
    pub deleted: bool,
    /// The ID of the deleted trust.
    #[serde(default)]
    pub id: String,
}

impl DeleteOidcTrustsResponse {
    pub fn builder() -> DeleteOidcTrustsResponseBuilder {
        <DeleteOidcTrustsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteOidcTrustsResponseBuilder {
    deleted: Option<bool>,
    id: Option<String>,
}

impl DeleteOidcTrustsResponseBuilder {
    pub fn deleted(mut self, value: bool) -> Self {
        self.deleted = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeleteOidcTrustsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deleted`](DeleteOidcTrustsResponseBuilder::deleted)
    /// - [`id`](DeleteOidcTrustsResponseBuilder::id)
    pub fn build(self) -> Result<DeleteOidcTrustsResponse, BuildError> {
        Ok(DeleteOidcTrustsResponse {
            deleted: self
                .deleted
                .ok_or_else(|| BuildError::missing_field("deleted"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
