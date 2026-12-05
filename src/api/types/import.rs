pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Import {
    /// The account the data is imported into, prefixed `biz_`.
    #[serde(default)]
    pub account_id: String,
    /// When the import ended, as an ISO 8601 timestamp. Null while it runs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    /// When the import was created, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// How many records failed in all.
    #[serde(default)]
    pub error_count: i64,
    /// Why the whole import failed. Null otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    #[serde(default)]
    pub errors: Vec<ImportFailure>,
    /// Import ID, prefixed `imp_`.
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub preview: Vec<ImportPreview>,
    #[serde(default)]
    pub results: Vec<ImportCount>,
    /// Where the data comes from, like `jobber` or `shopify`.
    pub source: ImportSource,
    /// When the import started writing, as an ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    /// `previewing` reads the source. `ready` has a preview and waits for you to start it. `running` writes the data. `awaiting_transfer` is a Stripe import that wrote everything it could and waits for Stripe to send the saved cards, which subscriptions and payment methods need. `completed` and `failed` are final.
    pub status: ImportStatus,
    #[serde(default)]
    pub types: Vec<ImportTypesItem>,
    /// When the import last changed, as an ISO 8601 timestamp.
    #[serde(default)]
    pub updated_at: String,
    /// The store or creator page address. Null for file and Stripe sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl Import {
    pub fn builder() -> ImportBuilder {
        <ImportBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ImportBuilder {
    account_id: Option<String>,
    completed_at: Option<String>,
    created_at: Option<String>,
    error_count: Option<i64>,
    error_message: Option<String>,
    errors: Option<Vec<ImportFailure>>,
    id: Option<String>,
    preview: Option<Vec<ImportPreview>>,
    results: Option<Vec<ImportCount>>,
    source: Option<ImportSource>,
    started_at: Option<String>,
    status: Option<ImportStatus>,
    types: Option<Vec<ImportTypesItem>>,
    updated_at: Option<String>,
    url: Option<String>,
}

impl ImportBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn completed_at(mut self, value: impl Into<String>) -> Self {
        self.completed_at = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn error_count(mut self, value: i64) -> Self {
        self.error_count = Some(value);
        self
    }

    pub fn error_message(mut self, value: impl Into<String>) -> Self {
        self.error_message = Some(value.into());
        self
    }

    pub fn errors(mut self, value: Vec<ImportFailure>) -> Self {
        self.errors = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn preview(mut self, value: Vec<ImportPreview>) -> Self {
        self.preview = Some(value);
        self
    }

    pub fn results(mut self, value: Vec<ImportCount>) -> Self {
        self.results = Some(value);
        self
    }

    pub fn source(mut self, value: ImportSource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn started_at(mut self, value: impl Into<String>) -> Self {
        self.started_at = Some(value.into());
        self
    }

    pub fn status(mut self, value: ImportStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn types(mut self, value: Vec<ImportTypesItem>) -> Self {
        self.types = Some(value);
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Import`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](ImportBuilder::account_id)
    /// - [`created_at`](ImportBuilder::created_at)
    /// - [`error_count`](ImportBuilder::error_count)
    /// - [`errors`](ImportBuilder::errors)
    /// - [`id`](ImportBuilder::id)
    /// - [`preview`](ImportBuilder::preview)
    /// - [`results`](ImportBuilder::results)
    /// - [`source`](ImportBuilder::source)
    /// - [`status`](ImportBuilder::status)
    /// - [`types`](ImportBuilder::types)
    /// - [`updated_at`](ImportBuilder::updated_at)
    pub fn build(self) -> Result<Import, BuildError> {
        Ok(Import {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            completed_at: self.completed_at,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            error_count: self
                .error_count
                .ok_or_else(|| BuildError::missing_field("error_count"))?,
            error_message: self.error_message,
            errors: self
                .errors
                .ok_or_else(|| BuildError::missing_field("errors"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            preview: self
                .preview
                .ok_or_else(|| BuildError::missing_field("preview"))?,
            results: self
                .results
                .ok_or_else(|| BuildError::missing_field("results"))?,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            started_at: self.started_at,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            types: self
                .types
                .ok_or_else(|| BuildError::missing_field("types"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
            url: self.url,
        })
    }
}
