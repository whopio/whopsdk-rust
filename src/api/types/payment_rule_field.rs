pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PaymentRuleField {
    #[serde(default)]
    pub actions: Vec<PaymentRuleFieldActionsItem>,
    /// The payment attribute this condition reads. A rule that reads `user_age_hours` must also have a condition on a different field.
    pub field: PaymentRuleFieldField,
    /// The largest value this field accepts, or `null` when the field is not numeric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum: Option<i64>,
    /// The smallest value this field accepts, or `null` when the field is not numeric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum: Option<i64>,
    #[serde(default)]
    pub operators: Vec<PaymentRuleFieldOperatorsItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<PaymentRuleFieldOption>>,
    /// When a rule on this field runs. An `after_authorization` field reads the bank's answer, so its rule runs after the bank authorizes the card. A rule cannot mix fields from both stages.
    pub stage: PaymentRuleFieldStage,
    /// The type of value this field compares against.
    pub r#type: PaymentRuleFieldType,
}

impl PaymentRuleField {
    pub fn builder() -> PaymentRuleFieldBuilder {
        <PaymentRuleFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentRuleFieldBuilder {
    actions: Option<Vec<PaymentRuleFieldActionsItem>>,
    field: Option<PaymentRuleFieldField>,
    maximum: Option<i64>,
    minimum: Option<i64>,
    operators: Option<Vec<PaymentRuleFieldOperatorsItem>>,
    options: Option<Vec<PaymentRuleFieldOption>>,
    stage: Option<PaymentRuleFieldStage>,
    r#type: Option<PaymentRuleFieldType>,
}

impl PaymentRuleFieldBuilder {
    pub fn actions(mut self, value: Vec<PaymentRuleFieldActionsItem>) -> Self {
        self.actions = Some(value);
        self
    }

    pub fn field(mut self, value: PaymentRuleFieldField) -> Self {
        self.field = Some(value);
        self
    }

    pub fn maximum(mut self, value: i64) -> Self {
        self.maximum = Some(value);
        self
    }

    pub fn minimum(mut self, value: i64) -> Self {
        self.minimum = Some(value);
        self
    }

    pub fn operators(mut self, value: Vec<PaymentRuleFieldOperatorsItem>) -> Self {
        self.operators = Some(value);
        self
    }

    pub fn options(mut self, value: Vec<PaymentRuleFieldOption>) -> Self {
        self.options = Some(value);
        self
    }

    pub fn stage(mut self, value: PaymentRuleFieldStage) -> Self {
        self.stage = Some(value);
        self
    }

    pub fn r#type(mut self, value: PaymentRuleFieldType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PaymentRuleField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`actions`](PaymentRuleFieldBuilder::actions)
    /// - [`field`](PaymentRuleFieldBuilder::field)
    /// - [`operators`](PaymentRuleFieldBuilder::operators)
    /// - [`stage`](PaymentRuleFieldBuilder::stage)
    /// - [`r#type`](PaymentRuleFieldBuilder::r#type)
    pub fn build(self) -> Result<PaymentRuleField, BuildError> {
        Ok(PaymentRuleField {
            actions: self
                .actions
                .ok_or_else(|| BuildError::missing_field("actions"))?,
            field: self
                .field
                .ok_or_else(|| BuildError::missing_field("field"))?,
            maximum: self.maximum,
            minimum: self.minimum,
            operators: self
                .operators
                .ok_or_else(|| BuildError::missing_field("operators"))?,
            options: self.options,
            stage: self
                .stage
                .ok_or_else(|| BuildError::missing_field("stage"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
