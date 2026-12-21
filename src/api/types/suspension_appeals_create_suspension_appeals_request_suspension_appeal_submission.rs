pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateSuspensionAppealsRequestSuspensionAppealSubmission {
    /// The account IDs and suspension timestamps displayed in the appeal context.
    #[serde(default)]
    pub accounts: Vec<CreateSuspensionAppealsRequestSuspensionAppealSubmissionAccountsItem>,
    /// Optional context for the reviewer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_information: Option<String>,
    /// What the business sells and what customers receive. Optional with a video. Must contain at least 30 words if provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_description: Option<String>,
    /// How purchases are delivered and customers supported. Optional with a video. Must contain at least 30 words if provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_fulfillment: Option<String>,
    /// Optional explanation of why the suspension should be reconsidered and what changed. Must contain at least 30 words if provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_remediation: Option<String>,
    /// Private file IDs uploaded by the caller, at most 10 MB each. A signed-in caller must include at least one when the context returns receipts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence_file_ids: Option<Vec<String>>,
    /// Supporting website links, with or without http or https. Bare domains use https. Stored for reviewers. Never fetched automatically.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence_links: Option<Vec<String>>,
    /// Fulfillment proofs for receipts returned by the context. A signed-in caller must include one for every receipt. An API key caller may omit them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proofs: Option<Vec<CreateSuspensionAppealsRequestSuspensionAppealSubmissionProofsItem>>,
    /// Optional private video file ID, prefixed file_. Upload a recording of at most 50 MB to replace the written answers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_file_id: Option<String>,
}

impl CreateSuspensionAppealsRequestSuspensionAppealSubmission {
    pub fn builder() -> CreateSuspensionAppealsRequestSuspensionAppealSubmissionBuilder {
        <CreateSuspensionAppealsRequestSuspensionAppealSubmissionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSuspensionAppealsRequestSuspensionAppealSubmissionBuilder {
    accounts: Option<Vec<CreateSuspensionAppealsRequestSuspensionAppealSubmissionAccountsItem>>,
    additional_information: Option<String>,
    business_description: Option<String>,
    business_fulfillment: Option<String>,
    business_remediation: Option<String>,
    evidence_file_ids: Option<Vec<String>>,
    evidence_links: Option<Vec<String>>,
    proofs: Option<Vec<CreateSuspensionAppealsRequestSuspensionAppealSubmissionProofsItem>>,
    video_file_id: Option<String>,
}

impl CreateSuspensionAppealsRequestSuspensionAppealSubmissionBuilder {
    pub fn accounts(
        mut self,
        value: Vec<CreateSuspensionAppealsRequestSuspensionAppealSubmissionAccountsItem>,
    ) -> Self {
        self.accounts = Some(value);
        self
    }

    pub fn additional_information(mut self, value: impl Into<String>) -> Self {
        self.additional_information = Some(value.into());
        self
    }

    pub fn business_description(mut self, value: impl Into<String>) -> Self {
        self.business_description = Some(value.into());
        self
    }

    pub fn business_fulfillment(mut self, value: impl Into<String>) -> Self {
        self.business_fulfillment = Some(value.into());
        self
    }

    pub fn business_remediation(mut self, value: impl Into<String>) -> Self {
        self.business_remediation = Some(value.into());
        self
    }

    pub fn evidence_file_ids(mut self, value: Vec<String>) -> Self {
        self.evidence_file_ids = Some(value);
        self
    }

    pub fn evidence_links(mut self, value: Vec<String>) -> Self {
        self.evidence_links = Some(value);
        self
    }

    pub fn proofs(
        mut self,
        value: Vec<CreateSuspensionAppealsRequestSuspensionAppealSubmissionProofsItem>,
    ) -> Self {
        self.proofs = Some(value);
        self
    }

    pub fn video_file_id(mut self, value: impl Into<String>) -> Self {
        self.video_file_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateSuspensionAppealsRequestSuspensionAppealSubmission`].
    /// This method will fail if any of the following fields are not set:
    /// - [`accounts`](CreateSuspensionAppealsRequestSuspensionAppealSubmissionBuilder::accounts)
    pub fn build(
        self,
    ) -> Result<CreateSuspensionAppealsRequestSuspensionAppealSubmission, BuildError> {
        Ok(CreateSuspensionAppealsRequestSuspensionAppealSubmission {
            accounts: self
                .accounts
                .ok_or_else(|| BuildError::missing_field("accounts"))?,
            additional_information: self.additional_information,
            business_description: self.business_description,
            business_fulfillment: self.business_fulfillment,
            business_remediation: self.business_remediation,
            evidence_file_ids: self.evidence_file_ids,
            evidence_links: self.evidence_links,
            proofs: self.proofs,
            video_file_id: self.video_file_id,
        })
    }
}
