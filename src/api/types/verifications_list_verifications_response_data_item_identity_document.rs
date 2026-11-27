pub use crate::prelude::*;

/// Identity document on file for the person. Individual verifications only. `null` until the person sends a document.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ListVerificationsResponseDataItemIdentityDocument {
    /// Two-letter ISO 3166-1 code of the country that issued the document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Review result of the document. `pending` until the review ends.
    pub status: ListVerificationsResponseDataItemIdentityDocumentStatus,
    /// Kind of identity document.
    pub r#type: ListVerificationsResponseDataItemIdentityDocumentType,
}

impl ListVerificationsResponseDataItemIdentityDocument {
    pub fn builder() -> ListVerificationsResponseDataItemIdentityDocumentBuilder {
        <ListVerificationsResponseDataItemIdentityDocumentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListVerificationsResponseDataItemIdentityDocumentBuilder {
    country: Option<String>,
    status: Option<ListVerificationsResponseDataItemIdentityDocumentStatus>,
    r#type: Option<ListVerificationsResponseDataItemIdentityDocumentType>,
}

impl ListVerificationsResponseDataItemIdentityDocumentBuilder {
    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn status(
        mut self,
        value: ListVerificationsResponseDataItemIdentityDocumentStatus,
    ) -> Self {
        self.status = Some(value);
        self
    }

    pub fn r#type(mut self, value: ListVerificationsResponseDataItemIdentityDocumentType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListVerificationsResponseDataItemIdentityDocument`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](ListVerificationsResponseDataItemIdentityDocumentBuilder::status)
    /// - [`r#type`](ListVerificationsResponseDataItemIdentityDocumentBuilder::r#type)
    pub fn build(self) -> Result<ListVerificationsResponseDataItemIdentityDocument, BuildError> {
        Ok(ListVerificationsResponseDataItemIdentityDocument {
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
