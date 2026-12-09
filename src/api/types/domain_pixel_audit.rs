pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DomainPixelAudit {
    /// When the latest audit finished, as an ISO 8601 timestamp.
    #[serde(default)]
    pub checked_at: String,
    /// Step-by-step instructions for the AI assistant or developer that edits the site, with the code to add. `null` when there is nothing to fix.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix_prompt: Option<String>,
    #[serde(default)]
    pub fixes: Vec<DomainPixelAuditFix>,
    /// What the latest audit found, in one plain sentence for the account's owner, with the account's own numbers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headline: Option<String>,
    /// When checking the domain with `pixel_audit` can start a new audit, as an ISO 8601 timestamp. A site is audited at most once an hour. `null` when the next check can start one now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_check_at: Option<String>,
    #[serde(default)]
    pub pages_checked: Vec<String>,
    #[serde(default)]
    pub recordings: Vec<DomainPixelAuditRecording>,
    /// Whether an audit is running now. `running`: a new audit is checking the site, and its result replaces this one when it finishes. `idle`: no audit is running.
    pub status: DomainPixelAuditStatus,
    /// The result of the latest audit. `healthy`: tracking works on the pages checked. `issues_found`: the audit proved problems the account has to fix. `needs_review`: the audit found likely problems it could not prove.
    pub verdict: DomainPixelAuditVerdict,
    /// The ID of the account's Whop website, prefixed `app_`, when the audit checked a page it serves. `null` when the checked pages are hosted elsewhere.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whop_website_id: Option<String>,
}

impl DomainPixelAudit {
    pub fn builder() -> DomainPixelAuditBuilder {
        <DomainPixelAuditBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DomainPixelAuditBuilder {
    checked_at: Option<String>,
    fix_prompt: Option<String>,
    fixes: Option<Vec<DomainPixelAuditFix>>,
    headline: Option<String>,
    next_check_at: Option<String>,
    pages_checked: Option<Vec<String>>,
    recordings: Option<Vec<DomainPixelAuditRecording>>,
    status: Option<DomainPixelAuditStatus>,
    verdict: Option<DomainPixelAuditVerdict>,
    whop_website_id: Option<String>,
}

impl DomainPixelAuditBuilder {
    pub fn checked_at(mut self, value: impl Into<String>) -> Self {
        self.checked_at = Some(value.into());
        self
    }

    pub fn fix_prompt(mut self, value: impl Into<String>) -> Self {
        self.fix_prompt = Some(value.into());
        self
    }

    pub fn fixes(mut self, value: Vec<DomainPixelAuditFix>) -> Self {
        self.fixes = Some(value);
        self
    }

    pub fn headline(mut self, value: impl Into<String>) -> Self {
        self.headline = Some(value.into());
        self
    }

    pub fn next_check_at(mut self, value: impl Into<String>) -> Self {
        self.next_check_at = Some(value.into());
        self
    }

    pub fn pages_checked(mut self, value: Vec<String>) -> Self {
        self.pages_checked = Some(value);
        self
    }

    pub fn recordings(mut self, value: Vec<DomainPixelAuditRecording>) -> Self {
        self.recordings = Some(value);
        self
    }

    pub fn status(mut self, value: DomainPixelAuditStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn verdict(mut self, value: DomainPixelAuditVerdict) -> Self {
        self.verdict = Some(value);
        self
    }

    pub fn whop_website_id(mut self, value: impl Into<String>) -> Self {
        self.whop_website_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DomainPixelAudit`].
    /// This method will fail if any of the following fields are not set:
    /// - [`checked_at`](DomainPixelAuditBuilder::checked_at)
    /// - [`fixes`](DomainPixelAuditBuilder::fixes)
    /// - [`pages_checked`](DomainPixelAuditBuilder::pages_checked)
    /// - [`recordings`](DomainPixelAuditBuilder::recordings)
    /// - [`status`](DomainPixelAuditBuilder::status)
    /// - [`verdict`](DomainPixelAuditBuilder::verdict)
    pub fn build(self) -> Result<DomainPixelAudit, BuildError> {
        Ok(DomainPixelAudit {
            checked_at: self
                .checked_at
                .ok_or_else(|| BuildError::missing_field("checked_at"))?,
            fix_prompt: self.fix_prompt,
            fixes: self
                .fixes
                .ok_or_else(|| BuildError::missing_field("fixes"))?,
            headline: self.headline,
            next_check_at: self.next_check_at,
            pages_checked: self
                .pages_checked
                .ok_or_else(|| BuildError::missing_field("pages_checked"))?,
            recordings: self
                .recordings
                .ok_or_else(|| BuildError::missing_field("recordings"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            verdict: self
                .verdict
                .ok_or_else(|| BuildError::missing_field("verdict"))?,
            whop_website_id: self.whop_website_id,
        })
    }
}
