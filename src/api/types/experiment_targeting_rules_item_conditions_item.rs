pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ExperimentTargetingRulesItemConditionsItem {
    /// Property name or flag key. Set when `type` is `property` or `flag`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// Comparison to apply. `any` and `none` test whether the subject's value is in `value`. `eq` and `neq` test equality. `gt`, `gte`, `lt` and `lte` compare numbers, or `major.minor.patch` versions on `property` conditions. A condition never matches a subject that has no value for it.
    pub operator: ExperimentTargetingRulesItemConditionsItemOperator,
    /// What the condition matches. `user_id` matches the subject's user ID. `account_id` matches the subject's account ID, prefixed `biz_`. `property` matches the subject property that `field` names. `flag` matches whether the boolean flag that `field` names is on for the subject. When that flag is not active, the experiment is off for every subject.
    pub r#type: ExperimentTargetingRulesItemConditionsItemType,
    pub value: serde_json::Value,
}

impl ExperimentTargetingRulesItemConditionsItem {
    pub fn builder() -> ExperimentTargetingRulesItemConditionsItemBuilder {
        <ExperimentTargetingRulesItemConditionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExperimentTargetingRulesItemConditionsItemBuilder {
    field: Option<String>,
    operator: Option<ExperimentTargetingRulesItemConditionsItemOperator>,
    r#type: Option<ExperimentTargetingRulesItemConditionsItemType>,
    value: Option<serde_json::Value>,
}

impl ExperimentTargetingRulesItemConditionsItemBuilder {
    pub fn field(mut self, value: impl Into<String>) -> Self {
        self.field = Some(value.into());
        self
    }

    pub fn operator(mut self, value: ExperimentTargetingRulesItemConditionsItemOperator) -> Self {
        self.operator = Some(value);
        self
    }

    pub fn r#type(mut self, value: ExperimentTargetingRulesItemConditionsItemType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn value(mut self, value: serde_json::Value) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ExperimentTargetingRulesItemConditionsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`operator`](ExperimentTargetingRulesItemConditionsItemBuilder::operator)
    /// - [`r#type`](ExperimentTargetingRulesItemConditionsItemBuilder::r#type)
    /// - [`value`](ExperimentTargetingRulesItemConditionsItemBuilder::value)
    pub fn build(self) -> Result<ExperimentTargetingRulesItemConditionsItem, BuildError> {
        Ok(ExperimentTargetingRulesItemConditionsItem {
            field: self.field,
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
