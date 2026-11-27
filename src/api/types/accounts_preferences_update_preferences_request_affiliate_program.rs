pub use crate::prelude::*;

/// The account's affiliate program. Only the fields you send change, and fields left out keep their current values. To clear a field, set it to `null`. To turn affiliates on or off, set `global_affiliate_status` and `member_affiliate_status` on each product with `PATCH /products/{id}`. Requires the `affiliate:update` scope on your API key.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdatePreferencesRequestAffiliateProgram {
    /// The questions the affiliate application asks, in order. A question with an `id` is updated, a question without one is added, and questions left out are removed. Up to 20 questions. Pass an empty array or `null` to remove every question.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_questions:
        Option<Vec<UpdatePreferencesRequestAffiliateProgramApplicationQuestionsItem>>,
    /// Whether a person must apply and get approval to become an affiliate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_required: Option<bool>,
    /// The product to feature for affiliates, prefixed `prod_`. It must belong to the account and allow global affiliates. Pass `null` to clear it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub featured_product_id: Option<String>,
    /// The instructions for the account's affiliates. Pass `null` or an empty string to clear them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
}

impl UpdatePreferencesRequestAffiliateProgram {
    pub fn builder() -> UpdatePreferencesRequestAffiliateProgramBuilder {
        <UpdatePreferencesRequestAffiliateProgramBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePreferencesRequestAffiliateProgramBuilder {
    application_questions:
        Option<Vec<UpdatePreferencesRequestAffiliateProgramApplicationQuestionsItem>>,
    application_required: Option<bool>,
    featured_product_id: Option<String>,
    instructions: Option<String>,
}

impl UpdatePreferencesRequestAffiliateProgramBuilder {
    pub fn application_questions(
        mut self,
        value: Vec<UpdatePreferencesRequestAffiliateProgramApplicationQuestionsItem>,
    ) -> Self {
        self.application_questions = Some(value);
        self
    }

    pub fn application_required(mut self, value: bool) -> Self {
        self.application_required = Some(value);
        self
    }

    pub fn featured_product_id(mut self, value: impl Into<String>) -> Self {
        self.featured_product_id = Some(value.into());
        self
    }

    pub fn instructions(mut self, value: impl Into<String>) -> Self {
        self.instructions = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdatePreferencesRequestAffiliateProgram`].
    pub fn build(self) -> Result<UpdatePreferencesRequestAffiliateProgram, BuildError> {
        Ok(UpdatePreferencesRequestAffiliateProgram {
            application_questions: self.application_questions,
            application_required: self.application_required,
            featured_product_id: self.featured_product_id,
            instructions: self.instructions,
        })
    }
}
