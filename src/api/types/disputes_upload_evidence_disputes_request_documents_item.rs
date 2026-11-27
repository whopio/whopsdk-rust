pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UploadEvidenceDisputesRequestDocumentsItem {
    /// The ID returned by a direct upload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_upload_id: Option<String>,
    /// What this document proves. `return_policy`, `cancellation_policy` and `terms_of_service` are the seller's policy documents. A policy document replaces the account's copy for this dispute. `return_policy`, `cancellation_policy` and `customer_communication` also replace the matching fixed evidence slot. `shipping_policy` is the seller's shipping terms. `customer_communication` is correspondence with the buyer, such as a support thread or chat log. `product_image` is a photo of the product or service the buyer received. `physical_fulfillment` is proof that a physical order shipped and arrived. `digital_fulfillment` is proof that the buyer accessed a digital product. `customer_order_history` is the buyer's past orders with this seller. `prior_transactions` is the buyer's payment history across the platform, for a fraud defense. `customer_session` is checkout data, such as IP address, device fingerprint, AVS and CVV results, and the 3D Secure result. `subscription` is membership lifecycle evidence, such as renewals, cancellation and reminders sent. `complete_evidence` is the seller's whole response as one PDF of at most 19 pages, and it must be the only document. Whop sends a `complete_evidence` document to the processor in place of every other evidence field, attachment and document.
    pub document_type: UploadEvidenceDisputesRequestDocumentsItemDocumentType,
    /// The file itself. Send it as a file part to upload and attach in one call, or use `id`/`direct_upload_id` for a file that is already stored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The ID of a file already stored on Whop, prefixed `file_`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

impl UploadEvidenceDisputesRequestDocumentsItem {
    pub fn builder() -> UploadEvidenceDisputesRequestDocumentsItemBuilder {
        <UploadEvidenceDisputesRequestDocumentsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UploadEvidenceDisputesRequestDocumentsItemBuilder {
    direct_upload_id: Option<String>,
    document_type: Option<UploadEvidenceDisputesRequestDocumentsItemDocumentType>,
    file: Option<String>,
    id: Option<String>,
}

impl UploadEvidenceDisputesRequestDocumentsItemBuilder {
    pub fn direct_upload_id(mut self, value: impl Into<String>) -> Self {
        self.direct_upload_id = Some(value.into());
        self
    }

    pub fn document_type(
        mut self,
        value: UploadEvidenceDisputesRequestDocumentsItemDocumentType,
    ) -> Self {
        self.document_type = Some(value);
        self
    }

    pub fn file(mut self, value: impl Into<String>) -> Self {
        self.file = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UploadEvidenceDisputesRequestDocumentsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`document_type`](UploadEvidenceDisputesRequestDocumentsItemBuilder::document_type)
    pub fn build(self) -> Result<UploadEvidenceDisputesRequestDocumentsItem, BuildError> {
        Ok(UploadEvidenceDisputesRequestDocumentsItem {
            direct_upload_id: self.direct_upload_id,
            document_type: self
                .document_type
                .ok_or_else(|| BuildError::missing_field("document_type"))?,
            file: self.file,
            id: self.id,
        })
    }
}
