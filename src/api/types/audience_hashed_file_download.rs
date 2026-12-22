pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AudienceHashedFileDownload {
    /// Hashed row counts keyed by uppercase ISO 3166-1 alpha-2 country code (or `UNKNOWN` when absent).
    #[serde(default)]
    pub counts_by_country: HashMap<String, serde_json::Value>,
    /// When `url` expires, as an ISO 8601 timestamp.
    #[serde(default)]
    pub expires_at: String,
    /// Suggested filename for the downloaded CSV.
    #[serde(default)]
    pub filename: String,
    /// Column layout of the hashed CSV (`sha256_customer_list`: `email,phone,fn,ln,ct,st,zip,country`).
    pub format: AudienceHashedFileDownloadFormat,
    /// Intended use for this hashed customer list: `targeting`, `lookalike_seed`, or `exclusion`.
    pub purpose: AudienceHashedFileDownloadPurpose,
    /// Deduplicated hashed rows in the CSV.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub row_count: f64,
    /// Short-lived presigned download URL for the SHA-256 hashed customer list CSV. Expires in 15 minutes.
    #[serde(default)]
    pub url: String,
}

impl AudienceHashedFileDownload {
    pub fn builder() -> AudienceHashedFileDownloadBuilder {
        <AudienceHashedFileDownloadBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AudienceHashedFileDownloadBuilder {
    counts_by_country: Option<HashMap<String, serde_json::Value>>,
    expires_at: Option<String>,
    filename: Option<String>,
    format: Option<AudienceHashedFileDownloadFormat>,
    purpose: Option<AudienceHashedFileDownloadPurpose>,
    row_count: Option<f64>,
    url: Option<String>,
}

impl AudienceHashedFileDownloadBuilder {
    pub fn counts_by_country(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.counts_by_country = Some(value);
        self
    }

    pub fn expires_at(mut self, value: impl Into<String>) -> Self {
        self.expires_at = Some(value.into());
        self
    }

    pub fn filename(mut self, value: impl Into<String>) -> Self {
        self.filename = Some(value.into());
        self
    }

    pub fn format(mut self, value: AudienceHashedFileDownloadFormat) -> Self {
        self.format = Some(value);
        self
    }

    pub fn purpose(mut self, value: AudienceHashedFileDownloadPurpose) -> Self {
        self.purpose = Some(value);
        self
    }

    pub fn row_count(mut self, value: f64) -> Self {
        self.row_count = Some(value);
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AudienceHashedFileDownload`].
    /// This method will fail if any of the following fields are not set:
    /// - [`counts_by_country`](AudienceHashedFileDownloadBuilder::counts_by_country)
    /// - [`expires_at`](AudienceHashedFileDownloadBuilder::expires_at)
    /// - [`filename`](AudienceHashedFileDownloadBuilder::filename)
    /// - [`format`](AudienceHashedFileDownloadBuilder::format)
    /// - [`purpose`](AudienceHashedFileDownloadBuilder::purpose)
    /// - [`row_count`](AudienceHashedFileDownloadBuilder::row_count)
    /// - [`url`](AudienceHashedFileDownloadBuilder::url)
    pub fn build(self) -> Result<AudienceHashedFileDownload, BuildError> {
        Ok(AudienceHashedFileDownload {
            counts_by_country: self
                .counts_by_country
                .ok_or_else(|| BuildError::missing_field("counts_by_country"))?,
            expires_at: self
                .expires_at
                .ok_or_else(|| BuildError::missing_field("expires_at"))?,
            filename: self
                .filename
                .ok_or_else(|| BuildError::missing_field("filename"))?,
            format: self
                .format
                .ok_or_else(|| BuildError::missing_field("format"))?,
            purpose: self
                .purpose
                .ok_or_else(|| BuildError::missing_field("purpose"))?,
            row_count: self
                .row_count
                .ok_or_else(|| BuildError::missing_field("row_count"))?,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
        })
    }
}
