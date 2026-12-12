pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateArticlesRequestAttachmentsItem {
    /// ID of an uploaded file, prefixed `file_`.
    #[serde(default)]
    pub id: String,
}

impl CreateArticlesRequestAttachmentsItem {
    pub fn builder() -> CreateArticlesRequestAttachmentsItemBuilder {
        <CreateArticlesRequestAttachmentsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateArticlesRequestAttachmentsItemBuilder {
    id: Option<String>,
}

impl CreateArticlesRequestAttachmentsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateArticlesRequestAttachmentsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](CreateArticlesRequestAttachmentsItemBuilder::id)
    pub fn build(self) -> Result<CreateArticlesRequestAttachmentsItem, BuildError> {
        Ok(CreateArticlesRequestAttachmentsItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
