pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SuspensionAppealAccount {
    /// The account name at submission.
    #[serde(default)]
    pub display_name: String,
    /// When this suspended account can pay out its balance to its own payout method, as an ISO 8601 timestamp. A dispute can move it later. `null` before submission, when the account is not suspended, and when its suspension holds the balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub funds_release_at: Option<String>,
    /// Whole days from `suspended_at` until this suspended account can pay out its balance. A dispute can move it later. `null` whenever `funds_release_at` is `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub funds_release_days: Option<i64>,
    /// The personal account (user_) or business (biz_) covered by the appeal.
    #[serde(default)]
    pub id: String,
    /// The appeal outcome for this account, or null before submission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<SuspensionAppealAccountStatus>,
    /// When this suspension began, as an ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suspended_at: Option<String>,
}

impl SuspensionAppealAccount {
    pub fn builder() -> SuspensionAppealAccountBuilder {
        <SuspensionAppealAccountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SuspensionAppealAccountBuilder {
    display_name: Option<String>,
    funds_release_at: Option<String>,
    funds_release_days: Option<i64>,
    id: Option<String>,
    status: Option<SuspensionAppealAccountStatus>,
    suspended_at: Option<String>,
}

impl SuspensionAppealAccountBuilder {
    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    pub fn funds_release_at(mut self, value: impl Into<String>) -> Self {
        self.funds_release_at = Some(value.into());
        self
    }

    pub fn funds_release_days(mut self, value: i64) -> Self {
        self.funds_release_days = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn status(mut self, value: SuspensionAppealAccountStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn suspended_at(mut self, value: impl Into<String>) -> Self {
        self.suspended_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SuspensionAppealAccount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`display_name`](SuspensionAppealAccountBuilder::display_name)
    /// - [`id`](SuspensionAppealAccountBuilder::id)
    pub fn build(self) -> Result<SuspensionAppealAccount, BuildError> {
        Ok(SuspensionAppealAccount {
            display_name: self
                .display_name
                .ok_or_else(|| BuildError::missing_field("display_name"))?,
            funds_release_at: self.funds_release_at,
            funds_release_days: self.funds_release_days,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            status: self.status,
            suspended_at: self.suspended_at,
        })
    }
}
