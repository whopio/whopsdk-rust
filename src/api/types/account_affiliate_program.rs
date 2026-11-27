pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AccountAffiliateProgram {
    #[serde(default)]
    pub application_questions: Vec<AccountAffiliateProgramQuestion>,
    /// Whether a person must apply and get approval to become an affiliate of the account.
    #[serde(default)]
    pub application_required: bool,
    /// The product the account features for affiliates, prefixed `prod_`. `null` when none is featured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub featured_product_id: Option<String>,
    /// The instructions the account shows its affiliates on how to promote it. `null` when none are set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
}

impl AccountAffiliateProgram {
    pub fn builder() -> AccountAffiliateProgramBuilder {
        <AccountAffiliateProgramBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AccountAffiliateProgramBuilder {
    application_questions: Option<Vec<AccountAffiliateProgramQuestion>>,
    application_required: Option<bool>,
    featured_product_id: Option<String>,
    instructions: Option<String>,
}

impl AccountAffiliateProgramBuilder {
    pub fn application_questions(mut self, value: Vec<AccountAffiliateProgramQuestion>) -> Self {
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

    /// Consumes the builder and constructs a [`AccountAffiliateProgram`].
    /// This method will fail if any of the following fields are not set:
    /// - [`application_questions`](AccountAffiliateProgramBuilder::application_questions)
    /// - [`application_required`](AccountAffiliateProgramBuilder::application_required)
    pub fn build(self) -> Result<AccountAffiliateProgram, BuildError> {
        Ok(AccountAffiliateProgram {
            application_questions: self
                .application_questions
                .ok_or_else(|| BuildError::missing_field("application_questions"))?,
            application_required: self
                .application_required
                .ok_or_else(|| BuildError::missing_field("application_required"))?,
            featured_product_id: self.featured_product_id,
            instructions: self.instructions,
        })
    }
}
