pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RecommendedAction {
    /// The account the action is for, prefixed `biz_`.
    #[serde(default)]
    pub account_id: String,
    /// When the action was created, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// The experiment measuring the action's outcome, prefixed `expt_`. `null` when there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experiment_id: Option<String>,
    /// Recommended action ID, prefixed `reca_`.
    #[serde(default)]
    pub id: String,
    /// The change the action makes when it runs, to show before running it. A website change has `app_id`, a checkout change `plan_id`, an email `html`, a video ad `video_url`, an image ad `image_url` and an ad group switching what it optimizes for `previous_conversion_event`. New shapes can be added, so skip a preview you do not recognize. `null` while the action is `preparing`, or when the action has nothing to show.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<RecommendedActionPreview>,
    /// Why Whop recommends the action, written for the account owner.
    #[serde(default)]
    pub reasoning: String,
    /// The user who ran the action, prefixed `user_`. `null` until the action runs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_by_user_id: Option<String>,
    /// When the run ended, as an ISO 8601 timestamp. `null` until the run ends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_ended_at: Option<String>,
    /// When the run started, as an ISO 8601 timestamp. `null` until the action runs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_started_at: Option<String>,
    /// Where the action is. `preparing` while its work is built, and it cannot run yet. `ready` when it can run. `running` while its steps are sent. `executed` when every step succeeded. `failed` when the run ended before every step succeeded. `dismissed` when the owner chose not to run it. `superseded` when Whop retired it, such as for a newer action.
    pub status: RecommendedActionStatus,
    #[serde(default)]
    pub target_stats: Vec<RecommendedActionStat>,
    /// What the action does, written for the account owner.
    #[serde(default)]
    pub title: String,
    /// What kind of change the action makes. New values can be added, so skip an action whose type you do not know.
    pub r#type: RecommendedActionType,
    /// When the action was last updated, as an ISO 8601 timestamp.
    #[serde(default)]
    pub updated_at: String,
    /// The API calls the action makes when it runs. `null` while the action is `preparing`, when it was retired before that finished, or when it has no steps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow: Option<RecommendedActionWorkflow>,
}

impl RecommendedAction {
    pub fn builder() -> RecommendedActionBuilder {
        <RecommendedActionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionBuilder {
    account_id: Option<String>,
    created_at: Option<String>,
    experiment_id: Option<String>,
    id: Option<String>,
    preview: Option<RecommendedActionPreview>,
    reasoning: Option<String>,
    run_by_user_id: Option<String>,
    run_ended_at: Option<String>,
    run_started_at: Option<String>,
    status: Option<RecommendedActionStatus>,
    target_stats: Option<Vec<RecommendedActionStat>>,
    title: Option<String>,
    r#type: Option<RecommendedActionType>,
    updated_at: Option<String>,
    workflow: Option<RecommendedActionWorkflow>,
}

impl RecommendedActionBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn experiment_id(mut self, value: impl Into<String>) -> Self {
        self.experiment_id = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn preview(mut self, value: RecommendedActionPreview) -> Self {
        self.preview = Some(value);
        self
    }

    pub fn reasoning(mut self, value: impl Into<String>) -> Self {
        self.reasoning = Some(value.into());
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

    pub fn status(mut self, value: RecommendedActionStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn target_stats(mut self, value: Vec<RecommendedActionStat>) -> Self {
        self.target_stats = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: RecommendedActionType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    pub fn workflow(mut self, value: RecommendedActionWorkflow) -> Self {
        self.workflow = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RecommendedAction`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](RecommendedActionBuilder::account_id)
    /// - [`created_at`](RecommendedActionBuilder::created_at)
    /// - [`id`](RecommendedActionBuilder::id)
    /// - [`reasoning`](RecommendedActionBuilder::reasoning)
    /// - [`status`](RecommendedActionBuilder::status)
    /// - [`target_stats`](RecommendedActionBuilder::target_stats)
    /// - [`title`](RecommendedActionBuilder::title)
    /// - [`r#type`](RecommendedActionBuilder::r#type)
    /// - [`updated_at`](RecommendedActionBuilder::updated_at)
    pub fn build(self) -> Result<RecommendedAction, BuildError> {
        Ok(RecommendedAction {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            experiment_id: self.experiment_id,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            preview: self.preview,
            reasoning: self
                .reasoning
                .ok_or_else(|| BuildError::missing_field("reasoning"))?,
            run_by_user_id: self.run_by_user_id,
            run_ended_at: self.run_ended_at,
            run_started_at: self.run_started_at,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            target_stats: self
                .target_stats
                .ok_or_else(|| BuildError::missing_field("target_stats"))?,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
            workflow: self.workflow,
        })
    }
}
