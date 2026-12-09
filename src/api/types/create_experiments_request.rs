pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateExperimentsRequest {
    /// Owning account ID. Required; ownership cannot change.
    #[serde(default)]
    pub account_id: String,
    /// Randomization unit, and the only identity the assignment is keyed on. Evaluation fails rather than falling back to another identity. `user` (default) uses `subject[user_id]`. `account` uses `subject[account_id]`, so every user of an account gets the same arm. `anonymous` uses the anonymous id and survives sign-in. `member` uses `subject[member_id]`, the member of the account the subject is, with or without a user. Fixed after creation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bucket_by: Option<CreateExperimentsRequestBucketBy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control: Option<CreateExperimentsRequestControl>,
    /// How the experiment is decided. `autopilot` ends it as soon as a result is outside the margin of error, shipping the arm that won or keeping control if it lost. If its window passes with no clear result, `autopilot` keeps control. `require_approval` leaves every arm serving for the owner to end. Omit to leave it to the owner. Not accepted on feature flags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision_mode: Option<CreateExperimentsRequestDecisionMode>,
    /// Developer-chosen handle referenced from code, used in evaluation and results calls. Interchangeable with the returned `expt_` id anywhere the API takes an experiment identifier.
    #[serde(default)]
    pub flag_key: String,
    /// Required for full experiments; rejected on feature flags. Structure it as "If we [change] for [cohort], then [measurable behavior] will [increase/decrease], resulting in [business outcome], because [evidence]. Created by [name]." Evidence should be something real — a baseline number, a funnel breakdown — not a guess, and [name] is you, not something to leave blank.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hypothesis: Option<String>,
    /// `experiment` assigns its subjects to arms and takes `variants`. `beforeafter` compares a change with the period before it: it assigns nobody and reads `target_stats`, or its `related_resource`'s primary stats when left out. Defaults to `experiment`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<CreateExperimentsRequestKind>,
    /// Up to 20 key-value pairs you can attach to the experiment for your own use, such as which pages it changes. Keys are at most 40 characters and values at most 500.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, String>>,
    /// Human-readable display name. Defaults to `flag_key` when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Resource owned by the account that this experiment is bound to, such as an app or product. `null` when unbound. Fixed once the experiment first activates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub related_resource: Option<ExperimentResourceReference>,
    /// The measures the experiment sets out to move, as the stats API reads them. Only an account's experiment takes them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_stats: Option<Vec<ExperimentStat>>,
    /// Rules that decide which subjects qualify for the experiment. A subject that matches an `exclude` rule never qualifies. When there are `include` rules, a subject must match one of them and fall within its `pass_percentage`. Empty means every subject qualifies. Must be empty for a `beforeafter` experiment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targeting_rules: Option<Vec<CreateExperimentsRequestTargetingRulesItem>>,
    /// Treatment arms to create. Users outside every arm form the implicit `control` group. Required unless `feature_flag_only` is `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variants: Option<Vec<CreateExperimentsRequestVariantsItem>>,
}

impl CreateExperimentsRequest {
    pub fn builder() -> CreateExperimentsRequestBuilder {
        <CreateExperimentsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateExperimentsRequestBuilder {
    account_id: Option<String>,
    bucket_by: Option<CreateExperimentsRequestBucketBy>,
    control: Option<CreateExperimentsRequestControl>,
    decision_mode: Option<CreateExperimentsRequestDecisionMode>,
    flag_key: Option<String>,
    hypothesis: Option<String>,
    kind: Option<CreateExperimentsRequestKind>,
    metadata: Option<HashMap<String, String>>,
    name: Option<String>,
    related_resource: Option<ExperimentResourceReference>,
    target_stats: Option<Vec<ExperimentStat>>,
    targeting_rules: Option<Vec<CreateExperimentsRequestTargetingRulesItem>>,
    variants: Option<Vec<CreateExperimentsRequestVariantsItem>>,
}

impl CreateExperimentsRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn bucket_by(mut self, value: CreateExperimentsRequestBucketBy) -> Self {
        self.bucket_by = Some(value);
        self
    }

    pub fn control(mut self, value: CreateExperimentsRequestControl) -> Self {
        self.control = Some(value);
        self
    }

    pub fn decision_mode(mut self, value: CreateExperimentsRequestDecisionMode) -> Self {
        self.decision_mode = Some(value);
        self
    }

    pub fn flag_key(mut self, value: impl Into<String>) -> Self {
        self.flag_key = Some(value.into());
        self
    }

    pub fn hypothesis(mut self, value: impl Into<String>) -> Self {
        self.hypothesis = Some(value.into());
        self
    }

    pub fn kind(mut self, value: CreateExperimentsRequestKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn metadata(mut self, value: HashMap<String, String>) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn related_resource(mut self, value: ExperimentResourceReference) -> Self {
        self.related_resource = Some(value);
        self
    }

    pub fn target_stats(mut self, value: Vec<ExperimentStat>) -> Self {
        self.target_stats = Some(value);
        self
    }

    pub fn targeting_rules(
        mut self,
        value: Vec<CreateExperimentsRequestTargetingRulesItem>,
    ) -> Self {
        self.targeting_rules = Some(value);
        self
    }

    pub fn variants(mut self, value: Vec<CreateExperimentsRequestVariantsItem>) -> Self {
        self.variants = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateExperimentsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](CreateExperimentsRequestBuilder::account_id)
    /// - [`flag_key`](CreateExperimentsRequestBuilder::flag_key)
    pub fn build(self) -> Result<CreateExperimentsRequest, BuildError> {
        Ok(CreateExperimentsRequest {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            bucket_by: self.bucket_by,
            control: self.control,
            decision_mode: self.decision_mode,
            flag_key: self
                .flag_key
                .ok_or_else(|| BuildError::missing_field("flag_key"))?,
            hypothesis: self.hypothesis,
            kind: self.kind,
            metadata: self.metadata,
            name: self.name,
            related_resource: self.related_resource,
            target_stats: self.target_stats,
            targeting_rules: self.targeting_rules,
            variants: self.variants,
        })
    }
}
