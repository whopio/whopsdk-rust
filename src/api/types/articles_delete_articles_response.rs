pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteArticlesResponse {
    /// Always `true`. The article was deleted.
    #[serde(default)]
    pub deleted: bool,
    /// ID of the deleted article, prefixed `art_`.
    #[serde(default)]
    pub id: String,
}

impl DeleteArticlesResponse {
    pub fn builder() -> DeleteArticlesResponseBuilder {
        <DeleteArticlesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteArticlesResponseBuilder {
    deleted: Option<bool>,
    id: Option<String>,
}

impl DeleteArticlesResponseBuilder {
    pub fn deleted(mut self, value: bool) -> Self {
        self.deleted = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeleteArticlesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deleted`](DeleteArticlesResponseBuilder::deleted)
    /// - [`id`](DeleteArticlesResponseBuilder::id)
    pub fn build(self) -> Result<DeleteArticlesResponse, BuildError> {
        Ok(DeleteArticlesResponse {
            deleted: self
                .deleted
                .ok_or_else(|| BuildError::missing_field("deleted"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
