pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AudienceHashedFile {
    /// When the hashed CSV was last built, as an ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub built_at: Option<String>,
    /// Hashed row counts keyed by uppercase ISO 3166-1 alpha-2 country code (or `UNKNOWN` when absent).
    #[serde(default)]
    pub counts_by_country: HashMap<String, serde_json::Value>,
    /// Column layout of the hashed CSV (`sha256_customer_list`: `email,phone,fn,ln,ct,st,zip,country`).
    pub format: AudienceHashedFileFormat,
    /// Intended use for this hashed customer list: `targeting`, `lookalike_seed`, or `exclusion`.
    pub purpose: AudienceHashedFilePurpose,
    /// Whether a downloadable SHA-256 hashed customer list CSV is built and meets the privacy floor.
    #[serde(default)]
    pub ready: bool,
    /// Hashed rows in the CSV after exact-line deduplication of the first 2,000,000 unique lines (later rows are kept as written).
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub row_count: f64,
}

impl AudienceHashedFile {
    pub fn builder() -> AudienceHashedFileBuilder {
        <AudienceHashedFileBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AudienceHashedFileBuilder {
    built_at: Option<String>,
    counts_by_country: Option<HashMap<String, serde_json::Value>>,
    format: Option<AudienceHashedFileFormat>,
    purpose: Option<AudienceHashedFilePurpose>,
    ready: Option<bool>,
    row_count: Option<f64>,
}

impl AudienceHashedFileBuilder {
    pub fn built_at(mut self, value: impl Into<String>) -> Self {
        self.built_at = Some(value.into());
        self
    }

    pub fn counts_by_country(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.counts_by_country = Some(value);
        self
    }

    pub fn format(mut self, value: AudienceHashedFileFormat) -> Self {
        self.format = Some(value);
        self
    }

    pub fn purpose(mut self, value: AudienceHashedFilePurpose) -> Self {
        self.purpose = Some(value);
        self
    }

    pub fn ready(mut self, value: bool) -> Self {
        self.ready = Some(value);
        self
    }

    pub fn row_count(mut self, value: f64) -> Self {
        self.row_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AudienceHashedFile`].
    /// This method will fail if any of the following fields are not set:
    /// - [`counts_by_country`](AudienceHashedFileBuilder::counts_by_country)
    /// - [`format`](AudienceHashedFileBuilder::format)
    /// - [`purpose`](AudienceHashedFileBuilder::purpose)
    /// - [`ready`](AudienceHashedFileBuilder::ready)
    /// - [`row_count`](AudienceHashedFileBuilder::row_count)
    pub fn build(self) -> Result<AudienceHashedFile, BuildError> {
        Ok(AudienceHashedFile {
            built_at: self.built_at,
            counts_by_country: self
                .counts_by_country
                .ok_or_else(|| BuildError::missing_field("counts_by_country"))?,
            format: self
                .format
                .ok_or_else(|| BuildError::missing_field("format"))?,
            purpose: self
                .purpose
                .ok_or_else(|| BuildError::missing_field("purpose"))?,
            ready: self
                .ready
                .ok_or_else(|| BuildError::missing_field("ready"))?,
            row_count: self
                .row_count
                .ok_or_else(|| BuildError::missing_field("row_count"))?,
        })
    }
}
