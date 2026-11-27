pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PartnerRevenueLinesReportsResponsePageInfo {
    /// Pass as `after` for the next page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    /// Whether more rows follow this page.
    #[serde(default)]
    pub has_next_page: bool,
    /// Whether rows precede this page.
    #[serde(default)]
    pub has_previous_page: bool,
    /// The cursor of the first row on this page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cursor: Option<String>,
}

impl PartnerRevenueLinesReportsResponsePageInfo {
    pub fn builder() -> PartnerRevenueLinesReportsResponsePageInfoBuilder {
        <PartnerRevenueLinesReportsResponsePageInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PartnerRevenueLinesReportsResponsePageInfoBuilder {
    end_cursor: Option<String>,
    has_next_page: Option<bool>,
    has_previous_page: Option<bool>,
    start_cursor: Option<String>,
}

impl PartnerRevenueLinesReportsResponsePageInfoBuilder {
    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
        self
    }

    pub fn has_next_page(mut self, value: bool) -> Self {
        self.has_next_page = Some(value);
        self
    }

    pub fn has_previous_page(mut self, value: bool) -> Self {
        self.has_previous_page = Some(value);
        self
    }

    pub fn start_cursor(mut self, value: impl Into<String>) -> Self {
        self.start_cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PartnerRevenueLinesReportsResponsePageInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`has_next_page`](PartnerRevenueLinesReportsResponsePageInfoBuilder::has_next_page)
    /// - [`has_previous_page`](PartnerRevenueLinesReportsResponsePageInfoBuilder::has_previous_page)
    pub fn build(self) -> Result<PartnerRevenueLinesReportsResponsePageInfo, BuildError> {
        Ok(PartnerRevenueLinesReportsResponsePageInfo {
            end_cursor: self.end_cursor,
            has_next_page: self
                .has_next_page
                .ok_or_else(|| BuildError::missing_field("has_next_page"))?,
            has_previous_page: self
                .has_previous_page
                .ok_or_else(|| BuildError::missing_field("has_previous_page"))?,
            start_cursor: self.start_cursor,
        })
    }
}
