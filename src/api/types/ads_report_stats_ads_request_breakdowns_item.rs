pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReportStatsAdsRequestBreakdownsItem {
    /// What the entry is broken down by.
    pub dimension: ReportStatsAdsRequestBreakdownsItemDimension,
    /// This value's impressions in the hour so far. Zero when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub impressions: Option<ReportStatsAdsRequestBreakdownsItemImpressions>,
    /// The USD to be paid for this value in the hour so far, to the cent, like the hour's own `spend`.
    pub spend: ReportStatsAdsRequestBreakdownsItemSpend,
    /// One of Whop's values for the dimension, such as `female` or `25-34`. Send a country as its ISO 3166-1 alpha-2 code. A value outside the list is refused, and the error names the values the dimension takes.
    #[serde(default)]
    pub value: String,
}

impl ReportStatsAdsRequestBreakdownsItem {
    pub fn builder() -> ReportStatsAdsRequestBreakdownsItemBuilder {
        <ReportStatsAdsRequestBreakdownsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReportStatsAdsRequestBreakdownsItemBuilder {
    dimension: Option<ReportStatsAdsRequestBreakdownsItemDimension>,
    impressions: Option<ReportStatsAdsRequestBreakdownsItemImpressions>,
    spend: Option<ReportStatsAdsRequestBreakdownsItemSpend>,
    value: Option<String>,
}

impl ReportStatsAdsRequestBreakdownsItemBuilder {
    pub fn dimension(mut self, value: ReportStatsAdsRequestBreakdownsItemDimension) -> Self {
        self.dimension = Some(value);
        self
    }

    pub fn impressions(mut self, value: ReportStatsAdsRequestBreakdownsItemImpressions) -> Self {
        self.impressions = Some(value);
        self
    }

    pub fn spend(mut self, value: ReportStatsAdsRequestBreakdownsItemSpend) -> Self {
        self.spend = Some(value);
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ReportStatsAdsRequestBreakdownsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`dimension`](ReportStatsAdsRequestBreakdownsItemBuilder::dimension)
    /// - [`spend`](ReportStatsAdsRequestBreakdownsItemBuilder::spend)
    /// - [`value`](ReportStatsAdsRequestBreakdownsItemBuilder::value)
    pub fn build(self) -> Result<ReportStatsAdsRequestBreakdownsItem, BuildError> {
        Ok(ReportStatsAdsRequestBreakdownsItem {
            dimension: self
                .dimension
                .ok_or_else(|| BuildError::missing_field("dimension"))?,
            impressions: self.impressions,
            spend: self
                .spend
                .ok_or_else(|| BuildError::missing_field("spend"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
