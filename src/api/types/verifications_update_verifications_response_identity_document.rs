pub use crate::prelude::*;

/// Identity document on file for the person. Individual verifications only. `null` until the person sends a document.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateVerificationsResponseIdentityDocument {
    /// Two-letter ISO 3166-1 code of the country that issued the document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Review result of the document. `pending` until the review ends.
    pub status: UpdateVerificationsResponseIdentityDocumentStatus,
    /// Kind of identity document.
    pub r#type: UpdateVerificationsResponseIdentityDocumentType,
}

impl UpdateVerificationsResponseIdentityDocument {
    pub fn builder() -> UpdateVerificationsResponseIdentityDocumentBuilder {
        <UpdateVerificationsResponseIdentityDocumentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateVerificationsResponseIdentityDocumentBuilder {
    country: Option<String>,
    status: Option<UpdateVerificationsResponseIdentityDocumentStatus>,
    r#type: Option<UpdateVerificationsResponseIdentityDocumentType>,
}

impl UpdateVerificationsResponseIdentityDocumentBuilder {
    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn status(mut self, value: UpdateVerificationsResponseIdentityDocumentStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn r#type(mut self, value: UpdateVerificationsResponseIdentityDocumentType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateVerificationsResponseIdentityDocument`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](UpdateVerificationsResponseIdentityDocumentBuilder::status)
    /// - [`r#type`](UpdateVerificationsResponseIdentityDocumentBuilder::r#type)
    pub fn build(self) -> Result<UpdateVerificationsResponseIdentityDocument, BuildError> {
        Ok(UpdateVerificationsResponseIdentityDocument {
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
