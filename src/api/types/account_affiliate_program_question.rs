pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AccountAffiliateProgramQuestion {
    /// The input type of the answer.
    pub field_type: AccountAffiliateProgramQuestionFieldType,
    /// Question ID, prefixed `field_`.
    #[serde(default)]
    pub id: String,
    /// The question, shown as the field label.
    #[serde(default)]
    pub name: String,
    /// The question's position on the application, starting at 0.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub order: f64,
    /// Placeholder text shown in the empty answer field. `null` if none is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// Whether an applicant must answer this question.
    #[serde(default)]
    pub required: bool,
}

impl AccountAffiliateProgramQuestion {
    pub fn builder() -> AccountAffiliateProgramQuestionBuilder {
        <AccountAffiliateProgramQuestionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AccountAffiliateProgramQuestionBuilder {
    field_type: Option<AccountAffiliateProgramQuestionFieldType>,
    id: Option<String>,
    name: Option<String>,
    order: Option<f64>,
    placeholder: Option<String>,
    required: Option<bool>,
}

impl AccountAffiliateProgramQuestionBuilder {
    pub fn field_type(mut self, value: AccountAffiliateProgramQuestionFieldType) -> Self {
        self.field_type = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn order(mut self, value: f64) -> Self {
        self.order = Some(value);
        self
    }

    pub fn placeholder(mut self, value: impl Into<String>) -> Self {
        self.placeholder = Some(value.into());
        self
    }

    pub fn required(mut self, value: bool) -> Self {
        self.required = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AccountAffiliateProgramQuestion`].
    /// This method will fail if any of the following fields are not set:
    /// - [`field_type`](AccountAffiliateProgramQuestionBuilder::field_type)
    /// - [`id`](AccountAffiliateProgramQuestionBuilder::id)
    /// - [`name`](AccountAffiliateProgramQuestionBuilder::name)
    /// - [`order`](AccountAffiliateProgramQuestionBuilder::order)
    /// - [`required`](AccountAffiliateProgramQuestionBuilder::required)
    pub fn build(self) -> Result<AccountAffiliateProgramQuestion, BuildError> {
        Ok(AccountAffiliateProgramQuestion {
            field_type: self
                .field_type
                .ok_or_else(|| BuildError::missing_field("field_type"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            order: self
                .order
                .ok_or_else(|| BuildError::missing_field("order"))?,
            placeholder: self.placeholder,
            required: self
                .required
                .ok_or_else(|| BuildError::missing_field("required"))?,
        })
    }
}
