pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GenerateDocumentUrlVerificationsRequest {
    /// Image to download: the `front` or `back` of the identity document, or the `selfie`. A passport has no `back`.
    pub document: GenerateDocumentUrlVerificationsRequestDocument,
}

impl GenerateDocumentUrlVerificationsRequest {
    pub fn builder() -> GenerateDocumentUrlVerificationsRequestBuilder {
        <GenerateDocumentUrlVerificationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GenerateDocumentUrlVerificationsRequestBuilder {
    document: Option<GenerateDocumentUrlVerificationsRequestDocument>,
}

impl GenerateDocumentUrlVerificationsRequestBuilder {
    pub fn document(mut self, value: GenerateDocumentUrlVerificationsRequestDocument) -> Self {
        self.document = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GenerateDocumentUrlVerificationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`document`](GenerateDocumentUrlVerificationsRequestBuilder::document)
    pub fn build(self) -> Result<GenerateDocumentUrlVerificationsRequest, BuildError> {
        Ok(GenerateDocumentUrlVerificationsRequest {
            document: self
                .document
                .ok_or_else(|| BuildError::missing_field("document"))?,
        })
    }
}
