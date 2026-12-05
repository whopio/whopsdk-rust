pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ImportFailure {
    /// Why the record was not imported.
    #[serde(default)]
    pub message: String,
    /// The record's ID in the source.
    #[serde(default)]
    pub source_id: String,
    /// The data type of the record that failed.
    pub r#type: ImportFailureType,
}

impl ImportFailure {
    pub fn builder() -> ImportFailureBuilder {
        <ImportFailureBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ImportFailureBuilder {
    message: Option<String>,
    source_id: Option<String>,
    r#type: Option<ImportFailureType>,
}

impl ImportFailureBuilder {
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn source_id(mut self, value: impl Into<String>) -> Self {
        self.source_id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: ImportFailureType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ImportFailure`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](ImportFailureBuilder::message)
    /// - [`source_id`](ImportFailureBuilder::source_id)
    /// - [`r#type`](ImportFailureBuilder::r#type)
    pub fn build(self) -> Result<ImportFailure, BuildError> {
        Ok(ImportFailure {
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
            source_id: self
                .source_id
                .ok_or_else(|| BuildError::missing_field("source_id"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
