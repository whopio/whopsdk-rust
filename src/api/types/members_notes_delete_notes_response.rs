pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteNotesResponse {
    /// Always `true`.
    #[serde(default)]
    pub deleted: bool,
    /// The ID of the deleted note, prefixed `note_`.
    #[serde(default)]
    pub id: String,
}

impl DeleteNotesResponse {
    pub fn builder() -> DeleteNotesResponseBuilder {
        <DeleteNotesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteNotesResponseBuilder {
    deleted: Option<bool>,
    id: Option<String>,
}

impl DeleteNotesResponseBuilder {
    pub fn deleted(mut self, value: bool) -> Self {
        self.deleted = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeleteNotesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deleted`](DeleteNotesResponseBuilder::deleted)
    /// - [`id`](DeleteNotesResponseBuilder::id)
    pub fn build(self) -> Result<DeleteNotesResponse, BuildError> {
        Ok(DeleteNotesResponse {
            deleted: self
                .deleted
                .ok_or_else(|| BuildError::missing_field("deleted"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
