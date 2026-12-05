pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ImportPreview {
    /// Records the source has for this type.
    #[serde(default)]
    pub total: i64,
    /// The data type these counts are for.
    pub r#type: ImportPreviewType,
}

impl ImportPreview {
    pub fn builder() -> ImportPreviewBuilder {
        <ImportPreviewBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ImportPreviewBuilder {
    total: Option<i64>,
    r#type: Option<ImportPreviewType>,
}

impl ImportPreviewBuilder {
    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn r#type(mut self, value: ImportPreviewType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ImportPreview`].
    /// This method will fail if any of the following fields are not set:
    /// - [`total`](ImportPreviewBuilder::total)
    /// - [`r#type`](ImportPreviewBuilder::r#type)
    pub fn build(self) -> Result<ImportPreview, BuildError> {
        Ok(ImportPreview {
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
