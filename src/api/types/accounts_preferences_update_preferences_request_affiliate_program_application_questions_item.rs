pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdatePreferencesRequestAffiliateProgramApplicationQuestionsItem {
    /// The input type of the answer. Required for a new question.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_type:
        Option<UpdatePreferencesRequestAffiliateProgramApplicationQuestionsItemFieldType>,
    /// The ID of one of the account's questions, prefixed `field_`. Fields you leave out keep their values. An ID the account doesn't have is a `400`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The question, shown as the field label. Required for a new question.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Placeholder text shown in the empty field. Pass `null` to clear it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// Whether an answer is required. Defaults to `true` for a new question.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
}

impl UpdatePreferencesRequestAffiliateProgramApplicationQuestionsItem {
    pub fn builder() -> UpdatePreferencesRequestAffiliateProgramApplicationQuestionsItemBuilder {
        <UpdatePreferencesRequestAffiliateProgramApplicationQuestionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePreferencesRequestAffiliateProgramApplicationQuestionsItemBuilder {
    field_type: Option<UpdatePreferencesRequestAffiliateProgramApplicationQuestionsItemFieldType>,
    id: Option<String>,
    name: Option<String>,
    placeholder: Option<String>,
    required: Option<bool>,
}

impl UpdatePreferencesRequestAffiliateProgramApplicationQuestionsItemBuilder {
    pub fn field_type(
        mut self,
        value: UpdatePreferencesRequestAffiliateProgramApplicationQuestionsItemFieldType,
    ) -> Self {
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

    pub fn placeholder(mut self, value: impl Into<String>) -> Self {
        self.placeholder = Some(value.into());
        self
    }

    pub fn required(mut self, value: bool) -> Self {
        self.required = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdatePreferencesRequestAffiliateProgramApplicationQuestionsItem`].
    pub fn build(
        self,
    ) -> Result<UpdatePreferencesRequestAffiliateProgramApplicationQuestionsItem, BuildError> {
        Ok(
            UpdatePreferencesRequestAffiliateProgramApplicationQuestionsItem {
                field_type: self.field_type,
                id: self.id,
                name: self.name,
                placeholder: self.placeholder,
                required: self.required,
            },
        )
    }
}
