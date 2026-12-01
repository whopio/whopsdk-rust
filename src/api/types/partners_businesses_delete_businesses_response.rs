pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteBusinessesResponse {
    /// Always true.
    #[serde(default)]
    pub deleted: bool,
    /// ID of the deleted partner business.
    #[serde(default)]
    pub id: String,
}

impl DeleteBusinessesResponse {
    pub fn builder() -> DeleteBusinessesResponseBuilder {
        <DeleteBusinessesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteBusinessesResponseBuilder {
    deleted: Option<bool>,
    id: Option<String>,
}

impl DeleteBusinessesResponseBuilder {
    pub fn deleted(mut self, value: bool) -> Self {
        self.deleted = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeleteBusinessesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deleted`](DeleteBusinessesResponseBuilder::deleted)
    /// - [`id`](DeleteBusinessesResponseBuilder::id)
    pub fn build(self) -> Result<DeleteBusinessesResponse, BuildError> {
        Ok(DeleteBusinessesResponse {
            deleted: self
                .deleted
                .ok_or_else(|| BuildError::missing_field("deleted"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
