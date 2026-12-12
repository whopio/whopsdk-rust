pub use crate::prelude::*;

/// Image shown for the article. The file must be an image and must finish its upload first. Replaced as a whole. Send `null` to remove it.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateArticlesRequestThumbnail {
    /// ID of an uploaded image file, prefixed `file_`.
    #[serde(default)]
    pub id: String,
}

impl UpdateArticlesRequestThumbnail {
    pub fn builder() -> UpdateArticlesRequestThumbnailBuilder {
        <UpdateArticlesRequestThumbnailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateArticlesRequestThumbnailBuilder {
    id: Option<String>,
}

impl UpdateArticlesRequestThumbnailBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateArticlesRequestThumbnail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](UpdateArticlesRequestThumbnailBuilder::id)
    pub fn build(self) -> Result<UpdateArticlesRequestThumbnail, BuildError> {
        Ok(UpdateArticlesRequestThumbnail {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
