pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GenerateDocumentUrlVerificationsResponse {
    /// Image that the link downloads.
    pub document: GenerateDocumentUrlVerificationsResponseDocument,
    /// When the link stops working, as an ISO 8601 timestamp. Generate a new link after that.
    #[serde(default)]
    pub expires_at: String,
    /// A short-lived link to download the image. Anyone holding the link can download the image until it expires.
    #[serde(default)]
    pub url: String,
}

impl GenerateDocumentUrlVerificationsResponse {
    pub fn builder() -> GenerateDocumentUrlVerificationsResponseBuilder {
        <GenerateDocumentUrlVerificationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GenerateDocumentUrlVerificationsResponseBuilder {
    document: Option<GenerateDocumentUrlVerificationsResponseDocument>,
    expires_at: Option<String>,
    url: Option<String>,
}

impl GenerateDocumentUrlVerificationsResponseBuilder {
    pub fn document(mut self, value: GenerateDocumentUrlVerificationsResponseDocument) -> Self {
        self.document = Some(value);
        self
    }

    pub fn expires_at(mut self, value: impl Into<String>) -> Self {
        self.expires_at = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GenerateDocumentUrlVerificationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`document`](GenerateDocumentUrlVerificationsResponseBuilder::document)
    /// - [`expires_at`](GenerateDocumentUrlVerificationsResponseBuilder::expires_at)
    /// - [`url`](GenerateDocumentUrlVerificationsResponseBuilder::url)
    pub fn build(self) -> Result<GenerateDocumentUrlVerificationsResponse, BuildError> {
        Ok(GenerateDocumentUrlVerificationsResponse {
            document: self
                .document
                .ok_or_else(|| BuildError::missing_field("document"))?,
            expires_at: self
                .expires_at
                .ok_or_else(|| BuildError::missing_field("expires_at"))?,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
        })
    }
}
