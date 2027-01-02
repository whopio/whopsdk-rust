pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AdStat {
    /// The ID of the ad's campaign, prefixed `adcamp_`.
    #[serde(default)]
    pub ad_campaign_id: String,
    /// The ID of the ad's ad group, prefixed `adgrp_`.
    #[serde(default)]
    pub ad_group_id: String,
    /// The ad's ID, prefixed `ad_`, as sent.
    #[serde(default)]
    pub ad_id: String,
    /// The bid cap the runner last reported for the ad. `null` when it reported none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bid_cap: Option<Money>,
    #[serde(default)]
    pub breakdowns: Vec<AdStatBreakdown>,
    /// Always 0. Whop stores no clicks for a runner's hour: an ad's clicks are its Whop pixel page views, counted when its stats are shown.
    #[serde(default)]
    pub clicks: i64,
    /// Comments on the ad in the hour. Zero when left out, which replaces comments already recorded for the hour.
    #[serde(default)]
    pub comments: i64,
    /// The cost cap the runner last reported for the ad. `null` when it reported none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_cap: Option<Money>,
    /// Start of the hour, as an ISO 8601 timestamp.
    #[serde(default)]
    pub hour_started_at: String,
    /// The ad's impressions in the hour.
    #[serde(default)]
    pub impressions: i64,
    /// Likes on the ad in the hour. Zero when left out, which replaces likes already recorded for the hour.
    #[serde(default)]
    pub likes: i64,
    /// Shares of the ad in the hour. Zero when left out, which replaces shares already recorded for the hour.
    #[serde(default)]
    pub shares: i64,
    /// The spend recorded for the ad in the hour, exactly as reported.
    #[serde(default)]
    pub spend: Money,
}

impl AdStat {
    pub fn builder() -> AdStatBuilder {
        <AdStatBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdStatBuilder {
    ad_campaign_id: Option<String>,
    ad_group_id: Option<String>,
    ad_id: Option<String>,
    bid_cap: Option<Money>,
    breakdowns: Option<Vec<AdStatBreakdown>>,
    clicks: Option<i64>,
    comments: Option<i64>,
    cost_cap: Option<Money>,
    hour_started_at: Option<String>,
    impressions: Option<i64>,
    likes: Option<i64>,
    shares: Option<i64>,
    spend: Option<Money>,
}

impl AdStatBuilder {
    pub fn ad_campaign_id(mut self, value: impl Into<String>) -> Self {
        self.ad_campaign_id = Some(value.into());
        self
    }

    pub fn ad_group_id(mut self, value: impl Into<String>) -> Self {
        self.ad_group_id = Some(value.into());
        self
    }

    pub fn ad_id(mut self, value: impl Into<String>) -> Self {
        self.ad_id = Some(value.into());
        self
    }

    pub fn bid_cap(mut self, value: Money) -> Self {
        self.bid_cap = Some(value);
        self
    }

    pub fn breakdowns(mut self, value: Vec<AdStatBreakdown>) -> Self {
        self.breakdowns = Some(value);
        self
    }

    pub fn clicks(mut self, value: i64) -> Self {
        self.clicks = Some(value);
        self
    }

    pub fn comments(mut self, value: i64) -> Self {
        self.comments = Some(value);
        self
    }

    pub fn cost_cap(mut self, value: Money) -> Self {
        self.cost_cap = Some(value);
        self
    }

    pub fn hour_started_at(mut self, value: impl Into<String>) -> Self {
        self.hour_started_at = Some(value.into());
        self
    }

    pub fn impressions(mut self, value: i64) -> Self {
        self.impressions = Some(value);
        self
    }

    pub fn likes(mut self, value: i64) -> Self {
        self.likes = Some(value);
        self
    }

    pub fn shares(mut self, value: i64) -> Self {
        self.shares = Some(value);
        self
    }

    pub fn spend(mut self, value: Money) -> Self {
        self.spend = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdStat`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ad_campaign_id`](AdStatBuilder::ad_campaign_id)
    /// - [`ad_group_id`](AdStatBuilder::ad_group_id)
    /// - [`ad_id`](AdStatBuilder::ad_id)
    /// - [`breakdowns`](AdStatBuilder::breakdowns)
    /// - [`clicks`](AdStatBuilder::clicks)
    /// - [`comments`](AdStatBuilder::comments)
    /// - [`hour_started_at`](AdStatBuilder::hour_started_at)
    /// - [`impressions`](AdStatBuilder::impressions)
    /// - [`likes`](AdStatBuilder::likes)
    /// - [`shares`](AdStatBuilder::shares)
    /// - [`spend`](AdStatBuilder::spend)
    pub fn build(self) -> Result<AdStat, BuildError> {
        Ok(AdStat {
            ad_campaign_id: self
                .ad_campaign_id
                .ok_or_else(|| BuildError::missing_field("ad_campaign_id"))?,
            ad_group_id: self
                .ad_group_id
                .ok_or_else(|| BuildError::missing_field("ad_group_id"))?,
            ad_id: self
                .ad_id
                .ok_or_else(|| BuildError::missing_field("ad_id"))?,
            bid_cap: self.bid_cap,
            breakdowns: self
                .breakdowns
                .ok_or_else(|| BuildError::missing_field("breakdowns"))?,
            clicks: self
                .clicks
                .ok_or_else(|| BuildError::missing_field("clicks"))?,
            comments: self
                .comments
                .ok_or_else(|| BuildError::missing_field("comments"))?,
            cost_cap: self.cost_cap,
            hour_started_at: self
                .hour_started_at
                .ok_or_else(|| BuildError::missing_field("hour_started_at"))?,
            impressions: self
                .impressions
                .ok_or_else(|| BuildError::missing_field("impressions"))?,
            likes: self
                .likes
                .ok_or_else(|| BuildError::missing_field("likes"))?,
            shares: self
                .shares
                .ok_or_else(|| BuildError::missing_field("shares"))?,
            spend: self
                .spend
                .ok_or_else(|| BuildError::missing_field("spend"))?,
        })
    }
}
