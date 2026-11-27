pub use crate::prelude::*;

/// Identity document on file for the person. Individual verifications only. `null` until the person sends a document.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RetrieveVerificationsResponseIdentityDocument {
    /// Two-letter ISO 3166-1 code of the country that issued the document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Review result of the document. `pending` until the review ends.
    pub status: RetrieveVerificationsResponseIdentityDocumentStatus,
    /// Kind of identity document.
    pub r#type: RetrieveVerificationsResponseIdentityDocumentType,
}

impl RetrieveVerificationsResponseIdentityDocument {
    pub fn builder() -> RetrieveVerificationsResponseIdentityDocumentBuilder {
        <RetrieveVerificationsResponseIdentityDocumentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveVerificationsResponseIdentityDocumentBuilder {
    country: Option<String>,
    status: Option<RetrieveVerificationsResponseIdentityDocumentStatus>,
    r#type: Option<RetrieveVerificationsResponseIdentityDocumentType>,
}

impl RetrieveVerificationsResponseIdentityDocumentBuilder {
    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn status(mut self, value: RetrieveVerificationsResponseIdentityDocumentStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn r#type(mut self, value: RetrieveVerificationsResponseIdentityDocumentType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RetrieveVerificationsResponseIdentityDocument`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](RetrieveVerificationsResponseIdentityDocumentBuilder::status)
    /// - [`r#type`](RetrieveVerificationsResponseIdentityDocumentBuilder::r#type)
    pub fn build(self) -> Result<RetrieveVerificationsResponseIdentityDocument, BuildError> {
        Ok(RetrieveVerificationsResponseIdentityDocument {
            country: self.country,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
