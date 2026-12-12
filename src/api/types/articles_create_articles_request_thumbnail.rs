pub use crate::prelude::*;

/// Image shown for the article. The file must be an image and must finish its upload first. Replaced as a whole. Send `null` to remove it.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateArticlesRequestThumbnail {
    /// ID of an uploaded image file, prefixed `file_`.
    #[serde(default)]
    pub id: String,
}

impl CreateArticlesRequestThumbnail {
    pub fn builder() -> CreateArticlesRequestThumbnailBuilder {
        <CreateArticlesRequestThumbnailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateArticlesRequestThumbnailBuilder {
    id: Option<String>,
}

impl CreateArticlesRequestThumbnailBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateArticlesRequestThumbnail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](CreateArticlesRequestThumbnailBuilder::id)
    pub fn build(self) -> Result<CreateArticlesRequestThumbnail, BuildError> {
        Ok(CreateArticlesRequestThumbnail {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
