pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ReportStatsAdsRequest {
    /// The ad's ID, prefixed `ad_`: the campaign's ad or the runner's copy of it.
    #[serde(default)]
    pub ad_id: String,
    /// The bid cap the ad runs under on your network now, in USD to the cent. It's the most the ad bids for a result. Omit or send `null` when it runs without one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bid_cap: Option<ReportStatsAdsRequestBidCap>,
    /// The ad's hour split by audience or placement, such as by gender or age. Each entry is one value of one dimension, with its spend and impressions so far. A dimension sent replaces what the hour held for it, and a value left out of it drops to zero. A dimension not sent keeps what it held. A dimension's values can add up to less than the hour's totals, but not more.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breakdowns: Option<Vec<ReportStatsAdsRequestBreakdownsItem>>,
    /// Comments on the ad in the hour so far. Zero when left out, which replaces comments already recorded for the hour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comments: Option<ReportStatsAdsRequestComments>,
    /// The cost cap the ad runs under on your network now, in USD to the cent. It's the average cost per result the network keeps the ad to. Omit or send `null` when it runs without one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_cap: Option<ReportStatsAdsRequestCostCap>,
    /// Start of the hour, on the hour, for an hour that has already started.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub hour_started_at: DateTime<FixedOffset>,
    /// The ad's impressions in the hour so far. Zero when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub impressions: Option<ReportStatsAdsRequestImpressions>,
    /// Likes on the ad in the hour so far. Zero when left out, which replaces likes already recorded for the hour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub likes: Option<ReportStatsAdsRequestLikes>,
    /// Shares of the ad in the hour so far. Zero when left out, which replaces shares already recorded for the hour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares: Option<ReportStatsAdsRequestShares>,
    /// Total in USD for this ad so far this hour, to the cent, including your margin. Required while the campaign is still running. For a 5% margin on a 100.00 daily budget, spend 95.00 on ads and report 100.00 across the day. After the campaign is completed, leave it out to keep the spend already recorded, or send that same spend. A higher spend is refused.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spend: Option<ReportStatsAdsRequestSpend>,
}

impl ReportStatsAdsRequest {
    pub fn builder() -> ReportStatsAdsRequestBuilder {
        <ReportStatsAdsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReportStatsAdsRequestBuilder {
    ad_id: Option<String>,
    bid_cap: Option<ReportStatsAdsRequestBidCap>,
    breakdowns: Option<Vec<ReportStatsAdsRequestBreakdownsItem>>,
    comments: Option<ReportStatsAdsRequestComments>,
    cost_cap: Option<ReportStatsAdsRequestCostCap>,
    hour_started_at: Option<DateTime<FixedOffset>>,
    impressions: Option<ReportStatsAdsRequestImpressions>,
    likes: Option<ReportStatsAdsRequestLikes>,
    shares: Option<ReportStatsAdsRequestShares>,
    spend: Option<ReportStatsAdsRequestSpend>,
}

impl ReportStatsAdsRequestBuilder {
    pub fn ad_id(mut self, value: impl Into<String>) -> Self {
        self.ad_id = Some(value.into());
        self
    }

    pub fn bid_cap(mut self, value: ReportStatsAdsRequestBidCap) -> Self {
        self.bid_cap = Some(value);
        self
    }

    pub fn breakdowns(mut self, value: Vec<ReportStatsAdsRequestBreakdownsItem>) -> Self {
        self.breakdowns = Some(value);
        self
    }

    pub fn comments(mut self, value: ReportStatsAdsRequestComments) -> Self {
        self.comments = Some(value);
        self
    }

    pub fn cost_cap(mut self, value: ReportStatsAdsRequestCostCap) -> Self {
        self.cost_cap = Some(value);
        self
    }

    pub fn hour_started_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.hour_started_at = Some(value);
        self
    }

    pub fn impressions(mut self, value: ReportStatsAdsRequestImpressions) -> Self {
        self.impressions = Some(value);
        self
    }

    pub fn likes(mut self, value: ReportStatsAdsRequestLikes) -> Self {
        self.likes = Some(value);
        self
    }

    pub fn shares(mut self, value: ReportStatsAdsRequestShares) -> Self {
        self.shares = Some(value);
        self
    }

    pub fn spend(mut self, value: ReportStatsAdsRequestSpend) -> Self {
        self.spend = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReportStatsAdsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ad_id`](ReportStatsAdsRequestBuilder::ad_id)
    /// - [`hour_started_at`](ReportStatsAdsRequestBuilder::hour_started_at)
    pub fn build(self) -> Result<ReportStatsAdsRequest, BuildError> {
        Ok(ReportStatsAdsRequest {
            ad_id: self
                .ad_id
                .ok_or_else(|| BuildError::missing_field("ad_id"))?,
            bid_cap: self.bid_cap,
            breakdowns: self.breakdowns,
            comments: self.comments,
            cost_cap: self.cost_cap,
            hour_started_at: self
                .hour_started_at
                .ok_or_else(|| BuildError::missing_field("hour_started_at"))?,
            impressions: self.impressions,
            likes: self.likes,
            shares: self.shares,
            spend: self.spend,
        })
    }
}
