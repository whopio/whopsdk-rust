pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateExperimentsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control: Option<UpdateExperimentsRequestControl>,
    /// How the experiment is decided. `autopilot` ends it as soon as a result is outside the margin of error, shipping the arm that won or keeping control if it lost. If its window passes with no clear result, `autopilot` keeps control. `require_approval` leaves every arm serving for the owner to end. Send `null` to leave it to the owner. Not accepted on feature flags. Omit to leave unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision_mode: Option<UpdateExperimentsRequestDecisionMode>,
    /// Omit to leave unchanged. Send an empty string to clear it. Not accepted on feature flags. When setting it, structure it as "If we [change] for [cohort], then [measurable behavior] will [increase/decrease], resulting in [business outcome], because [evidence]. Created by [name]." same as on create.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hypothesis: Option<String>,
    /// Resource owned by the account that this experiment is bound to, such as an app or product. `null` when unbound. Fixed once the experiment first activates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub related_resource: Option<ExperimentResourceReference>,
    /// Rules that decide which subjects qualify for the experiment. A subject that matches an `exclude` rule never qualifies. When there are `include` rules, a subject must match one of them and fall within its `pass_percentage`. Empty means every subject qualifies. Must be empty for a `beforeafter` experiment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targeting_rules: Option<Vec<UpdateExperimentsRequestTargetingRulesItem>>,
    /// Grow treatment allocation. Pass every existing treatment with an equal-or-higher weight; append new names to add arms. Weights never decrease and arms are never removed. Omit to leave unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variants: Option<Vec<UpdateExperimentsRequestVariantsItem>>,
    /// Owning account ID. Required when `id` is a flag key, optional for an `expt_` ID.
    #[serde(skip)]
    pub account_id: Option<String>,
}

impl UpdateExperimentsRequest {
    pub fn builder() -> UpdateExperimentsRequestBuilder {
        <UpdateExperimentsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateExperimentsRequestBuilder {
    control: Option<UpdateExperimentsRequestControl>,
    decision_mode: Option<UpdateExperimentsRequestDecisionMode>,
    hypothesis: Option<String>,
    related_resource: Option<ExperimentResourceReference>,
    targeting_rules: Option<Vec<UpdateExperimentsRequestTargetingRulesItem>>,
    variants: Option<Vec<UpdateExperimentsRequestVariantsItem>>,
    account_id: Option<String>,
}

impl UpdateExperimentsRequestBuilder {
    pub fn control(mut self, value: UpdateExperimentsRequestControl) -> Self {
        self.control = Some(value);
        self
    }

    pub fn decision_mode(mut self, value: UpdateExperimentsRequestDecisionMode) -> Self {
        self.decision_mode = Some(value);
        self
    }

    pub fn hypothesis(mut self, value: impl Into<String>) -> Self {
        self.hypothesis = Some(value.into());
        self
    }

    pub fn related_resource(mut self, value: ExperimentResourceReference) -> Self {
        self.related_resource = Some(value);
        self
    }

    pub fn targeting_rules(
        mut self,
        value: Vec<UpdateExperimentsRequestTargetingRulesItem>,
    ) -> Self {
        self.targeting_rules = Some(value);
        self
    }

    pub fn variants(mut self, value: Vec<UpdateExperimentsRequestVariantsItem>) -> Self {
        self.variants = Some(value);
        self
    }

    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateExperimentsRequest`].
    pub fn build(self) -> Result<UpdateExperimentsRequest, BuildError> {
        Ok(UpdateExperimentsRequest {
            control: self.control,
            decision_mode: self.decision_mode,
            hypothesis: self.hypothesis,
            related_resource: self.related_resource,
            targeting_rules: self.targeting_rules,
            variants: self.variants,
            account_id: self.account_id,
        })
    }
}
