pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateAdCampaignsRequest {
    /// Deprecated: has no effect. An ad that another user adds to this campaign waits for your approval.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allows_optimizations: Option<bool>,
    /// How a campaign with its own budget bids. `minimum_cost` gets the most results for the budget. `average_target` is a cost cap: it holds the average cost per result to `desired_cost_per_result`. `maximum_target` is a bid cap: it never bids more than `desired_cost_per_result`. Defaults to `minimum_cost`. Ignored when `budget_optimization` is `ad_group`, where each ad group sets its own `bid_type`. An `awareness` campaign takes only `minimum_cost`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bid_type: Option<UpdateAdCampaignsRequestBidType>,
    /// The campaign budget in USD, which is what it is stored and billed in. Spent per day, or over the campaign's full run when its `budget_type` is `lifetime`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub budget_amount: Option<f64>,
    /// The campaign budget stated in the account's ads reporting currency (`budget_currency` on the response) instead of USD. Converted to USD at the current exchange rate and stored as budget_amount; an amount equal to the current budget_amount_local keeps the stored USD budget as is. Provide this or budget_amount, not both.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub budget_amount_local: Option<f64>,
    /// Which level owns the budget: the whole campaign (`ad_campaign`) or each ad group individually (`ad_group`). Only changeable before the campaign launches; switching to `ad_campaign` requires budget_amount in the same request, and switching to `ad_group` clears the campaign budget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget_optimization: Option<UpdateAdCampaignsRequestBudgetOptimization>,
    /// Whether `budget_amount` is spent per day (`daily`) or over the campaign's full run (`lifetime`). You can change it only while the campaign is a draft. Send `budget_amount` in the same request, or the switch clears the budget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget_type: Option<UpdateAdCampaignsRequestBudgetType>,
    /// Accepted only when it matches the campaign's current type, so a read can be sent back unchanged. The type is fixed at creation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign_type: Option<UpdateAdCampaignsRequestCampaignType>,
    /// Hours the campaign runs in each week, keyed by day, in the account's scheduling time zone. Each window runs from `start` to `end` on the hour, with `24:00` for midnight. A day's windows can't overlap or touch. A day that's empty or left out doesn't run. The schedule is replaced as a whole. `null` runs at every hour. Only for campaigns that own the budget. Setting one removes the schedules its ad groups set for themselves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_schedule: Option<UpdateAdCampaignsRequestDeliverySchedule>,
    /// The cost per result, in USD, you want this campaign to achieve. A target only, unless `bid_type` makes it a cost cap or a bid cap. An ad group's own `desired_cost_per_result` overrides it. For an `awareness` campaign, it's the cost per 1,000 impressions. `null` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desired_cost_per_result: Option<f64>,
    /// When the campaign stops delivering, as an ISO 8601 timestamp. Only for campaigns that own the budget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<String>,
    /// Regulated categories the campaign falls under. Editable on any campaign, draft or launched; pass an empty array to clear.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub special_ad_categories: Option<Vec<UpdateAdCampaignsRequestSpecialAdCategoriesItem>>,
    /// When the campaign starts delivering, as an ISO 8601 timestamp. Only for campaigns that own the budget. Once the campaign has started, it can only move earlier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<String>,
    /// Set to active to launch a draft campaign (moderates and pushes it live). Live-campaign pause and resume use the pause and unpause actions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<UpdateAdCampaignsRequestStatus>,
    /// The name of the campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl UpdateAdCampaignsRequest {
    pub fn builder() -> UpdateAdCampaignsRequestBuilder {
        <UpdateAdCampaignsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAdCampaignsRequestBuilder {
    allows_optimizations: Option<bool>,
    bid_type: Option<UpdateAdCampaignsRequestBidType>,
    budget_amount: Option<f64>,
    budget_amount_local: Option<f64>,
    budget_optimization: Option<UpdateAdCampaignsRequestBudgetOptimization>,
    budget_type: Option<UpdateAdCampaignsRequestBudgetType>,
    campaign_type: Option<UpdateAdCampaignsRequestCampaignType>,
    delivery_schedule: Option<UpdateAdCampaignsRequestDeliverySchedule>,
    desired_cost_per_result: Option<f64>,
    ends_at: Option<String>,
    special_ad_categories: Option<Vec<UpdateAdCampaignsRequestSpecialAdCategoriesItem>>,
    starts_at: Option<String>,
    status: Option<UpdateAdCampaignsRequestStatus>,
    title: Option<String>,
}

impl UpdateAdCampaignsRequestBuilder {
    pub fn allows_optimizations(mut self, value: bool) -> Self {
        self.allows_optimizations = Some(value);
        self
    }

    pub fn bid_type(mut self, value: UpdateAdCampaignsRequestBidType) -> Self {
        self.bid_type = Some(value);
        self
    }

    pub fn budget_amount(mut self, value: f64) -> Self {
        self.budget_amount = Some(value);
        self
    }

    pub fn budget_amount_local(mut self, value: f64) -> Self {
        self.budget_amount_local = Some(value);
        self
    }

    pub fn budget_optimization(
        mut self,
        value: UpdateAdCampaignsRequestBudgetOptimization,
    ) -> Self {
        self.budget_optimization = Some(value);
        self
    }

    pub fn budget_type(mut self, value: UpdateAdCampaignsRequestBudgetType) -> Self {
        self.budget_type = Some(value);
        self
    }

    pub fn campaign_type(mut self, value: UpdateAdCampaignsRequestCampaignType) -> Self {
        self.campaign_type = Some(value);
        self
    }

    pub fn delivery_schedule(mut self, value: UpdateAdCampaignsRequestDeliverySchedule) -> Self {
        self.delivery_schedule = Some(value);
        self
    }

    pub fn desired_cost_per_result(mut self, value: f64) -> Self {
        self.desired_cost_per_result = Some(value);
        self
    }

    pub fn ends_at(mut self, value: impl Into<String>) -> Self {
        self.ends_at = Some(value.into());
        self
    }

    pub fn special_ad_categories(
        mut self,
        value: Vec<UpdateAdCampaignsRequestSpecialAdCategoriesItem>,
    ) -> Self {
        self.special_ad_categories = Some(value);
        self
    }

    pub fn starts_at(mut self, value: impl Into<String>) -> Self {
        self.starts_at = Some(value.into());
        self
    }

    pub fn status(mut self, value: UpdateAdCampaignsRequestStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateAdCampaignsRequest`].
    pub fn build(self) -> Result<UpdateAdCampaignsRequest, BuildError> {
        Ok(UpdateAdCampaignsRequest {
            allows_optimizations: self.allows_optimizations,
            bid_type: self.bid_type,
            budget_amount: self.budget_amount,
            budget_amount_local: self.budget_amount_local,
            budget_optimization: self.budget_optimization,
            budget_type: self.budget_type,
            campaign_type: self.campaign_type,
            delivery_schedule: self.delivery_schedule,
            desired_cost_per_result: self.desired_cost_per_result,
            ends_at: self.ends_at,
            special_ad_categories: self.special_ad_categories,
            starts_at: self.starts_at,
            status: self.status,
            title: self.title,
        })
    }
}
