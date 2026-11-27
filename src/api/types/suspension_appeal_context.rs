pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SuspensionAppealContext {
    #[serde(default)]
    pub accounts: Vec<SuspensionAppealAccount>,
    /// Whether the caller can file this appeal.
    #[serde(default)]
    pub can_submit: bool,
    /// The statement the appellant signs by submitting.
    #[serde(default)]
    pub declaration: String,
    /// Business questions apply whenever the submission covers a business.
    pub form_subject: SuspensionAppealContextFormSubject,
    #[serde(default)]
    pub receipts: Vec<SuspensionAppealPayment>,
    /// The suspended account this context describes.
    #[serde(default)]
    pub subject: SuspensionAppealSubject,
}

impl SuspensionAppealContext {
    pub fn builder() -> SuspensionAppealContextBuilder {
        <SuspensionAppealContextBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SuspensionAppealContextBuilder {
    accounts: Option<Vec<SuspensionAppealAccount>>,
    can_submit: Option<bool>,
    declaration: Option<String>,
    form_subject: Option<SuspensionAppealContextFormSubject>,
    receipts: Option<Vec<SuspensionAppealPayment>>,
    subject: Option<SuspensionAppealSubject>,
}

impl SuspensionAppealContextBuilder {
    pub fn accounts(mut self, value: Vec<SuspensionAppealAccount>) -> Self {
        self.accounts = Some(value);
        self
    }

    pub fn can_submit(mut self, value: bool) -> Self {
        self.can_submit = Some(value);
        self
    }

    pub fn declaration(mut self, value: impl Into<String>) -> Self {
        self.declaration = Some(value.into());
        self
    }

    pub fn form_subject(mut self, value: SuspensionAppealContextFormSubject) -> Self {
        self.form_subject = Some(value);
        self
    }

    pub fn receipts(mut self, value: Vec<SuspensionAppealPayment>) -> Self {
        self.receipts = Some(value);
        self
    }

    pub fn subject(mut self, value: SuspensionAppealSubject) -> Self {
        self.subject = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SuspensionAppealContext`].
    /// This method will fail if any of the following fields are not set:
    /// - [`accounts`](SuspensionAppealContextBuilder::accounts)
    /// - [`can_submit`](SuspensionAppealContextBuilder::can_submit)
    /// - [`declaration`](SuspensionAppealContextBuilder::declaration)
    /// - [`form_subject`](SuspensionAppealContextBuilder::form_subject)
    /// - [`receipts`](SuspensionAppealContextBuilder::receipts)
    /// - [`subject`](SuspensionAppealContextBuilder::subject)
    pub fn build(self) -> Result<SuspensionAppealContext, BuildError> {
        Ok(SuspensionAppealContext {
            accounts: self
                .accounts
                .ok_or_else(|| BuildError::missing_field("accounts"))?,
            can_submit: self
                .can_submit
                .ok_or_else(|| BuildError::missing_field("can_submit"))?,
            declaration: self
                .declaration
                .ok_or_else(|| BuildError::missing_field("declaration"))?,
            form_subject: self
                .form_subject
                .ok_or_else(|| BuildError::missing_field("form_subject"))?,
            receipts: self
                .receipts
                .ok_or_else(|| BuildError::missing_field("receipts"))?,
            subject: self
                .subject
                .ok_or_else(|| BuildError::missing_field("subject"))?,
        })
    }
}
