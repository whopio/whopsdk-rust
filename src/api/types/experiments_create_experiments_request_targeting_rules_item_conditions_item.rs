pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateExperimentsRequestTargetingRulesItemConditionsItem {
    /// Property name or flag key. Required when `type` is `property` or `flag`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// Comparison to apply. `any` and `none` test whether the subject's value is in `value`. `eq` and `neq` test equality. `gt`, `gte`, `lt` and `lte` compare numbers, or `major.minor.patch` versions on `property` conditions. A condition never matches a subject that has no value for it.
    pub operator: CreateExperimentsRequestTargetingRulesItemConditionsItemOperator,
    /// What the condition matches. `user_id` matches the subject's user ID. `account_id` matches the subject's account ID, prefixed `biz_`. `property` matches the subject property that `field` names. `flag` matches whether the boolean flag that `field` names is on for the subject. Use `eq` with `true` or `false` for a `flag` condition. When that flag is not active, the experiment is off for every subject.
    pub r#type: CreateExperimentsRequestTargetingRulesItemConditionsItemType,
    pub value: serde_json::Value,
}

impl CreateExperimentsRequestTargetingRulesItemConditionsItem {
    pub fn builder() -> CreateExperimentsRequestTargetingRulesItemConditionsItemBuilder {
        <CreateExperimentsRequestTargetingRulesItemConditionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateExperimentsRequestTargetingRulesItemConditionsItemBuilder {
    field: Option<String>,
    operator: Option<CreateExperimentsRequestTargetingRulesItemConditionsItemOperator>,
    r#type: Option<CreateExperimentsRequestTargetingRulesItemConditionsItemType>,
    value: Option<serde_json::Value>,
}

impl CreateExperimentsRequestTargetingRulesItemConditionsItemBuilder {
    pub fn field(mut self, value: impl Into<String>) -> Self {
        self.field = Some(value.into());
        self
    }

    pub fn operator(
        mut self,
        value: CreateExperimentsRequestTargetingRulesItemConditionsItemOperator,
    ) -> Self {
        self.operator = Some(value);
        self
    }

    pub fn r#type(
        mut self,
        value: CreateExperimentsRequestTargetingRulesItemConditionsItemType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn value(mut self, value: serde_json::Value) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateExperimentsRequestTargetingRulesItemConditionsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`operator`](CreateExperimentsRequestTargetingRulesItemConditionsItemBuilder::operator)
    /// - [`r#type`](CreateExperimentsRequestTargetingRulesItemConditionsItemBuilder::r#type)
    /// - [`value`](CreateExperimentsRequestTargetingRulesItemConditionsItemBuilder::value)
    pub fn build(
        self,
    ) -> Result<CreateExperimentsRequestTargetingRulesItemConditionsItem, BuildError> {
        Ok(CreateExperimentsRequestTargetingRulesItemConditionsItem {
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
