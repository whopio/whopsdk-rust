pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct EconomicIntelligence {
    /// ID of the account this recommendation is for, prefixed `biz_`.
    #[serde(default)]
    pub account_id: String,
    /// Type of action recommended, or `null` when no type is assigned. New values may be added; handle unknown types gracefully.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_type: Option<String>,
    /// When the recommendation was created, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// When the recommendation was carried out, as an ISO 8601 timestamp, or `null` if it has not been.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub executed_at: Option<String>,
    /// Recommendation ID, prefixed `reca_`.
    #[serde(default)]
    pub id: String,
    /// Evidence and metrics supporting the recommendation, or `null` when no reasoning was provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    /// Where to view what the run produced, such as the published website or created product, or `null` when there is nothing to view.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_url: Option<String>,
    /// The user who started the run, prefixed `user_`, or `null` if it has not run or was started without a user, such as with an API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_by_user_id: Option<String>,
    /// When the run ended, whether executed or incomplete, as an ISO 8601 timestamp, or `null` if it has not ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_ended_at: Option<String>,
    /// When the run started, as an ISO 8601 timestamp, or `null` if it has not run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_started_at: Option<String>,
    /// `queued` waits for generation. `pending` is being generated or prepared. `ready` can run. `running` is sending its API calls. `executed` was carried out. `incomplete` ended before it was carried out. `superseded` was rejected or replaced.
    pub status: EconomicIntelligenceStatus,
    /// When the recommendation was rejected or replaced, as an ISO 8601 timestamp, or `null` if neither has occurred.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub superseded_at: Option<String>,
    /// Recommended action and its expected benefit, or `null` until generated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl EconomicIntelligence {
    pub fn builder() -> EconomicIntelligenceBuilder {
        <EconomicIntelligenceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EconomicIntelligenceBuilder {
    account_id: Option<String>,
    action_type: Option<String>,
    created_at: Option<String>,
    executed_at: Option<String>,
    id: Option<String>,
    reasoning: Option<String>,
    result_url: Option<String>,
    run_by_user_id: Option<String>,
    run_ended_at: Option<String>,
    run_started_at: Option<String>,
    status: Option<EconomicIntelligenceStatus>,
    superseded_at: Option<String>,
    title: Option<String>,
}

impl EconomicIntelligenceBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn action_type(mut self, value: impl Into<String>) -> Self {
        self.action_type = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn executed_at(mut self, value: impl Into<String>) -> Self {
        self.executed_at = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn reasoning(mut self, value: impl Into<String>) -> Self {
        self.reasoning = Some(value.into());
        self
    }

    pub fn result_url(mut self, value: impl Into<String>) -> Self {
        self.result_url = Some(value.into());
        self
    }

    pub fn run_by_user_id(mut self, value: impl Into<String>) -> Self {
        self.run_by_user_id = Some(value.into());
        self
    }

    pub fn run_ended_at(mut self, value: impl Into<String>) -> Self {
        self.run_ended_at = Some(value.into());
        self
    }

    pub fn run_started_at(mut self, value: impl Into<String>) -> Self {
        self.run_started_at = Some(value.into());
        self
    }

    pub fn status(mut self, value: EconomicIntelligenceStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn superseded_at(mut self, value: impl Into<String>) -> Self {
        self.superseded_at = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EconomicIntelligence`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](EconomicIntelligenceBuilder::account_id)
    /// - [`created_at`](EconomicIntelligenceBuilder::created_at)
    /// - [`id`](EconomicIntelligenceBuilder::id)
    /// - [`status`](EconomicIntelligenceBuilder::status)
    pub fn build(self) -> Result<EconomicIntelligence, BuildError> {
        Ok(EconomicIntelligence {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            action_type: self.action_type,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            executed_at: self.executed_at,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            reasoning: self.reasoning,
            result_url: self.result_url,
            run_by_user_id: self.run_by_user_id,
            run_ended_at: self.run_ended_at,
            run_started_at: self.run_started_at,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            superseded_at: self.superseded_at,
            title: self.title,
        })
    }
}
