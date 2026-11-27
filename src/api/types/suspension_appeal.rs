pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SuspensionAppeal {
    #[serde(default)]
    pub accounts: Vec<SuspensionAppealAccount>,
    /// When the appeal was signed and submitted, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// When the decision was recorded, as an ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decided_at: Option<String>,
    /// The same value as `reviewer_note`.
    /// DEPRECATED: Use `reviewer_note` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_reason: Option<String>,
    /// The appeal ID, prefixed inrq_.
    #[serde(default)]
    pub id: String,
    /// When Trust & Safety commits to a decision by, as an ISO 8601 timestamp.
    #[serde(default)]
    pub review_due_at: String,
    /// The note the reviewer wrote to the appellant about the decision. `null` until the appeal is decided, when the reviewer wrote none, or when the appeal covers accounts the viewer can't see.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reviewer_note: Option<String>,
    /// The review outcome.
    pub status: SuspensionAppealStatus,
    /// The suspended personal account (user_) or business (biz_) this appeal covers.
    #[serde(default)]
    pub subject_id: String,
}

impl SuspensionAppeal {
    pub fn builder() -> SuspensionAppealBuilder {
        <SuspensionAppealBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SuspensionAppealBuilder {
    accounts: Option<Vec<SuspensionAppealAccount>>,
    created_at: Option<String>,
    decided_at: Option<String>,
    external_reason: Option<String>,
    id: Option<String>,
    review_due_at: Option<String>,
    reviewer_note: Option<String>,
    status: Option<SuspensionAppealStatus>,
    subject_id: Option<String>,
}

impl SuspensionAppealBuilder {
    pub fn accounts(mut self, value: Vec<SuspensionAppealAccount>) -> Self {
        self.accounts = Some(value);
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn decided_at(mut self, value: impl Into<String>) -> Self {
        self.decided_at = Some(value.into());
        self
    }

    pub fn external_reason(mut self, value: impl Into<String>) -> Self {
        self.external_reason = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn review_due_at(mut self, value: impl Into<String>) -> Self {
        self.review_due_at = Some(value.into());
        self
    }

    pub fn reviewer_note(mut self, value: impl Into<String>) -> Self {
        self.reviewer_note = Some(value.into());
        self
    }

    pub fn status(mut self, value: SuspensionAppealStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn subject_id(mut self, value: impl Into<String>) -> Self {
        self.subject_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SuspensionAppeal`].
    /// This method will fail if any of the following fields are not set:
    /// - [`accounts`](SuspensionAppealBuilder::accounts)
    /// - [`created_at`](SuspensionAppealBuilder::created_at)
    /// - [`id`](SuspensionAppealBuilder::id)
    /// - [`review_due_at`](SuspensionAppealBuilder::review_due_at)
    /// - [`status`](SuspensionAppealBuilder::status)
    /// - [`subject_id`](SuspensionAppealBuilder::subject_id)
    pub fn build(self) -> Result<SuspensionAppeal, BuildError> {
        Ok(SuspensionAppeal {
            accounts: self
                .accounts
                .ok_or_else(|| BuildError::missing_field("accounts"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            decided_at: self.decided_at,
            external_reason: self.external_reason,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            review_due_at: self
                .review_due_at
                .ok_or_else(|| BuildError::missing_field("review_due_at"))?,
            reviewer_note: self.reviewer_note,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            subject_id: self
                .subject_id
                .ok_or_else(|| BuildError::missing_field("subject_id"))?,
        })
    }
}
