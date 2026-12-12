pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateArticlesRequestAttachmentsItem {
    /// ID of an uploaded file, prefixed `file_`.
    #[serde(default)]
    pub id: String,
}

impl UpdateArticlesRequestAttachmentsItem {
    pub fn builder() -> UpdateArticlesRequestAttachmentsItemBuilder {
        <UpdateArticlesRequestAttachmentsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateArticlesRequestAttachmentsItemBuilder {
    id: Option<String>,
}

impl UpdateArticlesRequestAttachmentsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateArticlesRequestAttachmentsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](UpdateArticlesRequestAttachmentsItemBuilder::id)
    pub fn build(self) -> Result<UpdateArticlesRequestAttachmentsItem, BuildError> {
        Ok(UpdateArticlesRequestAttachmentsItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
