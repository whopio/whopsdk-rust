pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RecommendedActionEmailPreview {
    /// The email's HTML, as rendered for one of the account's members when the action was written.
    #[serde(default)]
    pub html: String,
    /// The line an inbox shows after the subject. `null` when the email has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preheader: Option<String>,
    /// The email's subject line, as rendered for one of the account's members.
    #[serde(default)]
    pub subject: String,
}

impl RecommendedActionEmailPreview {
    pub fn builder() -> RecommendedActionEmailPreviewBuilder {
        <RecommendedActionEmailPreviewBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionEmailPreviewBuilder {
    html: Option<String>,
    preheader: Option<String>,
    subject: Option<String>,
}

impl RecommendedActionEmailPreviewBuilder {
    pub fn html(mut self, value: impl Into<String>) -> Self {
        self.html = Some(value.into());
        self
    }

    pub fn preheader(mut self, value: impl Into<String>) -> Self {
        self.preheader = Some(value.into());
        self
    }

    pub fn subject(mut self, value: impl Into<String>) -> Self {
        self.subject = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionEmailPreview`].
    /// This method will fail if any of the following fields are not set:
    /// - [`html`](RecommendedActionEmailPreviewBuilder::html)
    /// - [`subject`](RecommendedActionEmailPreviewBuilder::subject)
    pub fn build(self) -> Result<RecommendedActionEmailPreview, BuildError> {
        Ok(RecommendedActionEmailPreview {
            html: self.html.ok_or_else(|| BuildError::missing_field("html"))?,
            preheader: self.preheader,
            subject: self
                .subject
                .ok_or_else(|| BuildError::missing_field("subject"))?,
        })
    }
}
