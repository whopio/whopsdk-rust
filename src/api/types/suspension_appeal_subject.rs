pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SuspensionAppealSubject {
    /// The appeal already filed for this suspension, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub appeal: Option<SuspensionAppeal>,
    /// The last moment an appeal for this suspension is accepted, as an ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub appeal_deadline: Option<String>,
    /// The personal account email or business name shown to the appellant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Whether a new appeal can be filed for this suspension.
    #[serde(default)]
    pub eligible: bool,
    /// What happens to the account's balance during this suspension, written for the account holder in the request's locale. `null` when the account is not suspended, has no balance record, or its balance is not blocked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub funds_explanation: Option<String>,
    /// When this suspended account can pay out its balance to its own payout method, as an ISO 8601 timestamp. A dispute can move it later, and a past value means it already can. `null` when the account is not suspended, has no balance record, or its suspension holds the balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub funds_release_at: Option<String>,
    /// The suspended personal account (user_) or business (biz_).
    #[serde(default)]
    pub id: String,
    /// Why a new appeal cannot be filed, or null when eligible.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ineligible_reason: Option<SuspensionAppealSubjectIneligibleReason>,
    /// The platform that operates the business and asked for the suspension. `null` unless the code is `platform_request` and the platform is still active.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform_name: Option<String>,
    /// When the current suspension began, as an ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suspended_at: Option<String>,
    /// Why the account was suspended. `null` when the suspension has no current code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suspension_code: Option<SuspensionAppealSubjectSuspensionCode>,
    /// Where the account holder's sanctioned location is, as an ISO 3166-1 alpha-2 code. `UA` means one of the sanctioned regions of Ukraine, not the whole country. Null unless the code is `sanctions` and that location is sanctioned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suspension_country: Option<String>,
    /// Why the account was suspended, as one sentence written for the account holder in the request's locale. `null` when the account is not suspended. Also `null` for a personal account that has no current `suspension_code` but has a reason on file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suspension_explanation: Option<String>,
    /// The same sentence as `suspension_explanation`, with each link kept as Markdown, such as `[community guidelines](https://whop.com/guidelines)`. `null` when `suspension_explanation` is `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suspension_explanation_markdown: Option<String>,
    /// Sentence shown to the account holder for this suspension, such as `We cannot support your business due to fraudulent activity.` It is in the request's locale. A personal account suspended without a current `suspension_code` can show the reason it was given at the time. `null` when the account is not suspended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suspension_reason: Option<String>,
}

impl SuspensionAppealSubject {
    pub fn builder() -> SuspensionAppealSubjectBuilder {
        <SuspensionAppealSubjectBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SuspensionAppealSubjectBuilder {
    appeal: Option<SuspensionAppeal>,
    appeal_deadline: Option<String>,
    display_name: Option<String>,
    eligible: Option<bool>,
    funds_explanation: Option<String>,
    funds_release_at: Option<String>,
    id: Option<String>,
    ineligible_reason: Option<SuspensionAppealSubjectIneligibleReason>,
    platform_name: Option<String>,
    suspended_at: Option<String>,
    suspension_code: Option<SuspensionAppealSubjectSuspensionCode>,
    suspension_country: Option<String>,
    suspension_explanation: Option<String>,
    suspension_explanation_markdown: Option<String>,
    suspension_reason: Option<String>,
}

impl SuspensionAppealSubjectBuilder {
    pub fn appeal(mut self, value: SuspensionAppeal) -> Self {
        self.appeal = Some(value);
        self
    }

    pub fn appeal_deadline(mut self, value: impl Into<String>) -> Self {
        self.appeal_deadline = Some(value.into());
        self
    }

    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    pub fn eligible(mut self, value: bool) -> Self {
        self.eligible = Some(value);
        self
    }

    pub fn funds_explanation(mut self, value: impl Into<String>) -> Self {
        self.funds_explanation = Some(value.into());
        self
    }

    pub fn funds_release_at(mut self, value: impl Into<String>) -> Self {
        self.funds_release_at = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn ineligible_reason(mut self, value: SuspensionAppealSubjectIneligibleReason) -> Self {
        self.ineligible_reason = Some(value);
        self
    }

    pub fn platform_name(mut self, value: impl Into<String>) -> Self {
        self.platform_name = Some(value.into());
        self
    }

    pub fn suspended_at(mut self, value: impl Into<String>) -> Self {
        self.suspended_at = Some(value.into());
        self
    }

    pub fn suspension_code(mut self, value: SuspensionAppealSubjectSuspensionCode) -> Self {
        self.suspension_code = Some(value);
        self
    }

    pub fn suspension_country(mut self, value: impl Into<String>) -> Self {
        self.suspension_country = Some(value.into());
        self
    }

    pub fn suspension_explanation(mut self, value: impl Into<String>) -> Self {
        self.suspension_explanation = Some(value.into());
        self
    }

    pub fn suspension_explanation_markdown(mut self, value: impl Into<String>) -> Self {
        self.suspension_explanation_markdown = Some(value.into());
        self
    }

    pub fn suspension_reason(mut self, value: impl Into<String>) -> Self {
        self.suspension_reason = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SuspensionAppealSubject`].
    /// This method will fail if any of the following fields are not set:
    /// - [`eligible`](SuspensionAppealSubjectBuilder::eligible)
    /// - [`id`](SuspensionAppealSubjectBuilder::id)
    pub fn build(self) -> Result<SuspensionAppealSubject, BuildError> {
        Ok(SuspensionAppealSubject {
            appeal: self.appeal,
            appeal_deadline: self.appeal_deadline,
            display_name: self.display_name,
            eligible: self
                .eligible
                .ok_or_else(|| BuildError::missing_field("eligible"))?,
            funds_explanation: self.funds_explanation,
            funds_release_at: self.funds_release_at,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            ineligible_reason: self.ineligible_reason,
            platform_name: self.platform_name,
            suspended_at: self.suspended_at,
            suspension_code: self.suspension_code,
            suspension_country: self.suspension_country,
            suspension_explanation: self.suspension_explanation,
            suspension_explanation_markdown: self.suspension_explanation_markdown,
            suspension_reason: self.suspension_reason,
        })
    }
}
