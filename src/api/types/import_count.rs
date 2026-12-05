pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ImportCount {
    /// Records newly added.
    #[serde(default)]
    pub created: i64,
    /// Records that could not be imported. See `errors`.
    #[serde(default)]
    pub failed: i64,
    /// Records left as they were: already imported, or without the data needed to import them.
    #[serde(default)]
    pub skipped: i64,
    /// Records the source reported for this type.
    #[serde(default)]
    pub total: i64,
    /// The data type these counts are for.
    pub r#type: ImportCountType,
    /// Records that already existed and were updated.
    #[serde(default)]
    pub updated: i64,
}

impl ImportCount {
    pub fn builder() -> ImportCountBuilder {
        <ImportCountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ImportCountBuilder {
    created: Option<i64>,
    failed: Option<i64>,
    skipped: Option<i64>,
    total: Option<i64>,
    r#type: Option<ImportCountType>,
    updated: Option<i64>,
}

impl ImportCountBuilder {
    pub fn created(mut self, value: i64) -> Self {
        self.created = Some(value);
        self
    }

    pub fn failed(mut self, value: i64) -> Self {
        self.failed = Some(value);
        self
    }

    pub fn skipped(mut self, value: i64) -> Self {
        self.skipped = Some(value);
        self
    }

    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn r#type(mut self, value: ImportCountType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn updated(mut self, value: i64) -> Self {
        self.updated = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ImportCount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created`](ImportCountBuilder::created)
    /// - [`failed`](ImportCountBuilder::failed)
    /// - [`skipped`](ImportCountBuilder::skipped)
    /// - [`total`](ImportCountBuilder::total)
    /// - [`r#type`](ImportCountBuilder::r#type)
    /// - [`updated`](ImportCountBuilder::updated)
    pub fn build(self) -> Result<ImportCount, BuildError> {
        Ok(ImportCount {
            created: self
                .created
                .ok_or_else(|| BuildError::missing_field("created"))?,
            failed: self
                .failed
                .ok_or_else(|| BuildError::missing_field("failed"))?,
            skipped: self
                .skipped
                .ok_or_else(|| BuildError::missing_field("skipped"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            updated: self
                .updated
                .ok_or_else(|| BuildError::missing_field("updated"))?,
        })
    }
}
