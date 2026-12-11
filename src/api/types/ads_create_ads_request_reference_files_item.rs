pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateAdsRequestReferenceFilesItem {
    /// Uploaded file ID, prefixed `file_`.
    #[serde(default)]
    pub id: String,
}

impl CreateAdsRequestReferenceFilesItem {
    pub fn builder() -> CreateAdsRequestReferenceFilesItemBuilder {
        <CreateAdsRequestReferenceFilesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateAdsRequestReferenceFilesItemBuilder {
    id: Option<String>,
}

impl CreateAdsRequestReferenceFilesItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateAdsRequestReferenceFilesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](CreateAdsRequestReferenceFilesItemBuilder::id)
    pub fn build(self) -> Result<CreateAdsRequestReferenceFilesItem, BuildError> {
        Ok(CreateAdsRequestReferenceFilesItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
