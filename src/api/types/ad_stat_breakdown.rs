pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AdStatBreakdown {
    /// What the hour is broken down by.
    pub dimension: AdStatBreakdownDimension,
    /// The impressions recorded for this value in the hour.
    #[serde(default)]
    pub impressions: i64,
    /// The spend recorded for this value in the hour, exactly as reported.
    #[serde(default)]
    pub spend: Money,
    /// The dimension's value, from Whop's list for that dimension. A country is its ISO 3166-1 alpha-2 code.
    #[serde(default)]
    pub value: String,
}

impl AdStatBreakdown {
    pub fn builder() -> AdStatBreakdownBuilder {
        <AdStatBreakdownBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdStatBreakdownBuilder {
    dimension: Option<AdStatBreakdownDimension>,
    impressions: Option<i64>,
    spend: Option<Money>,
    value: Option<String>,
}

impl AdStatBreakdownBuilder {
    pub fn dimension(mut self, value: AdStatBreakdownDimension) -> Self {
        self.dimension = Some(value);
        self
    }

    pub fn impressions(mut self, value: i64) -> Self {
        self.impressions = Some(value);
        self
    }

    pub fn spend(mut self, value: Money) -> Self {
        self.spend = Some(value);
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AdStatBreakdown`].
    /// This method will fail if any of the following fields are not set:
    /// - [`dimension`](AdStatBreakdownBuilder::dimension)
    /// - [`impressions`](AdStatBreakdownBuilder::impressions)
    /// - [`spend`](AdStatBreakdownBuilder::spend)
    /// - [`value`](AdStatBreakdownBuilder::value)
    pub fn build(self) -> Result<AdStatBreakdown, BuildError> {
        Ok(AdStatBreakdown {
            dimension: self
                .dimension
                .ok_or_else(|| BuildError::missing_field("dimension"))?,
            impressions: self
                .impressions
                .ok_or_else(|| BuildError::missing_field("impressions"))?,
            spend: self
                .spend
                .ok_or_else(|| BuildError::missing_field("spend"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
