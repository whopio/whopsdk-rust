pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteLivestreamsResponse {
    /// Always `true`.
    #[serde(default)]
    pub deleted: bool,
    /// ID of the deleted livestream, prefixed `lfeed_`.
    #[serde(default)]
    pub id: String,
}

impl DeleteLivestreamsResponse {
    pub fn builder() -> DeleteLivestreamsResponseBuilder {
        <DeleteLivestreamsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteLivestreamsResponseBuilder {
    deleted: Option<bool>,
    id: Option<String>,
}

impl DeleteLivestreamsResponseBuilder {
    pub fn deleted(mut self, value: bool) -> Self {
        self.deleted = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeleteLivestreamsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deleted`](DeleteLivestreamsResponseBuilder::deleted)
    /// - [`id`](DeleteLivestreamsResponseBuilder::id)
    pub fn build(self) -> Result<DeleteLivestreamsResponse, BuildError> {
        Ok(DeleteLivestreamsResponse {
            deleted: self
                .deleted
                .ok_or_else(|| BuildError::missing_field("deleted"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
