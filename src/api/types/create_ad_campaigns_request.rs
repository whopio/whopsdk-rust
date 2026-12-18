pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateAdCampaignsRequest {
    /// The account to create the campaign under. Defaults to the account-scoped key's own account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Deprecated: has no effect. An ad that another user adds to this campaign waits for your approval.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allows_optimizations: Option<bool>,
    /// How a campaign with its own budget bids. `minimum_cost` gets the most results for the budget. `average_target` is a cost cap: it holds the average cost per result to `desired_cost_per_result`. `maximum_target` is a bid cap: it never bids more than `desired_cost_per_result`. Defaults to `minimum_cost`. Ignored when `budget_optimization` is `ad_group`, where each ad group sets its own `bid_type`. An `awareness` campaign takes only `minimum_cost`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bid_type: Option<CreateAdCampaignsRequestBidType>,
    /// The campaign's budget in USD, which is what it is stored and billed in. Required when budget_optimization is `ad_campaign` (or send budget_amount_local instead); omit when each ad group sets its own budget.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub budget_amount: Option<f64>,
    /// The campaign's budget stated in the account's ads reporting currency (`budget_currency` on the response) instead of USD. Converted to USD at the current exchange rate and stored as budget_amount. Provide this or budget_amount, not both.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub budget_amount_local: Option<f64>,
    /// Which level owns the budget: the whole campaign (`ad_campaign`) or each ad group individually (`ad_group`). Defaults to `ad_group`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget_optimization: Option<CreateAdCampaignsRequestBudgetOptimization>,
    /// Whether the budget is spent per day (`daily`) or over the campaign's full run (`lifetime`). Defaults to `daily`. A lifetime budget needs an `ends_at` before the campaign launches.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget_type: Option<CreateAdCampaignsRequestBudgetType>,
    /// The type of campaign. Defaults to `standard`. It can't change after the campaign is created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign_type: Option<CreateAdCampaignsRequestCampaignType>,
    /// Hours the campaign runs in each week, keyed by day, in the account's scheduling time zone. Each window runs from `start` to `end` on the hour, with `24:00` for midnight. A day's windows can't overlap or touch. A day that's empty or left out doesn't run. The schedule is replaced as a whole. `null` runs at every hour. Only for campaigns that own the budget. Setting one removes the schedules its ad groups set for themselves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_schedule: Option<CreateAdCampaignsRequestDeliverySchedule>,
    /// The cost per result, in USD, you want this campaign to achieve. A target only, unless `bid_type` makes it a cost cap or a bid cap. An ad group's own `desired_cost_per_result` overrides it. For an `awareness` campaign, it's the cost per 1,000 impressions. Omit or send `null` for no target.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desired_cost_per_result: Option<f64>,
    /// When the campaign stops delivering, as an ISO 8601 timestamp. Only for campaigns that own the budget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<String>,
    /// The goal the campaign optimizes toward.
    pub objective: CreateAdCampaignsRequestObjective,
    /// Regulated categories the campaign falls under. Ads in these categories are subject to extra targeting restrictions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub special_ad_categories: Option<Vec<CreateAdCampaignsRequestSpecialAdCategoriesItem>>,
    /// When the campaign starts delivering, as an ISO 8601 timestamp. Only for campaigns that own the budget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<String>,
    /// The title of the campaign.
    #[serde(default)]
    pub title: String,
}

impl CreateAdCampaignsRequest {
    pub fn builder() -> CreateAdCampaignsRequestBuilder {
        <CreateAdCampaignsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateAdCampaignsRequestBuilder {
    account_id: Option<String>,
    allows_optimizations: Option<bool>,
    bid_type: Option<CreateAdCampaignsRequestBidType>,
    budget_amount: Option<f64>,
    budget_amount_local: Option<f64>,
    budget_optimization: Option<CreateAdCampaignsRequestBudgetOptimization>,
    budget_type: Option<CreateAdCampaignsRequestBudgetType>,
    campaign_type: Option<CreateAdCampaignsRequestCampaignType>,
    delivery_schedule: Option<CreateAdCampaignsRequestDeliverySchedule>,
    desired_cost_per_result: Option<f64>,
    ends_at: Option<String>,
    objective: Option<CreateAdCampaignsRequestObjective>,
    special_ad_categories: Option<Vec<CreateAdCampaignsRequestSpecialAdCategoriesItem>>,
    starts_at: Option<String>,
    title: Option<String>,
}

impl CreateAdCampaignsRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn allows_optimizations(mut self, value: bool) -> Self {
        self.allows_optimizations = Some(value);
        self
    }

    pub fn bid_type(mut self, value: CreateAdCampaignsRequestBidType) -> Self {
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
        value: CreateAdCampaignsRequestBudgetOptimization,
    ) -> Self {
        self.budget_optimization = Some(value);
        self
    }

    pub fn budget_type(mut self, value: CreateAdCampaignsRequestBudgetType) -> Self {
        self.budget_type = Some(value);
        self
    }

    pub fn campaign_type(mut self, value: CreateAdCampaignsRequestCampaignType) -> Self {
        self.campaign_type = Some(value);
        self
    }

    pub fn delivery_schedule(mut self, value: CreateAdCampaignsRequestDeliverySchedule) -> Self {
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

    pub fn objective(mut self, value: CreateAdCampaignsRequestObjective) -> Self {
        self.objective = Some(value);
        self
    }

    pub fn special_ad_categories(
        mut self,
        value: Vec<CreateAdCampaignsRequestSpecialAdCategoriesItem>,
    ) -> Self {
        self.special_ad_categories = Some(value);
        self
    }

    pub fn starts_at(mut self, value: impl Into<String>) -> Self {
        self.starts_at = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateAdCampaignsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`objective`](CreateAdCampaignsRequestBuilder::objective)
    /// - [`title`](CreateAdCampaignsRequestBuilder::title)
    pub fn build(self) -> Result<CreateAdCampaignsRequest, BuildError> {
        Ok(CreateAdCampaignsRequest {
            account_id: self.account_id,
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
            objective: self
                .objective
                .ok_or_else(|| BuildError::missing_field("objective"))?,
            special_ad_categories: self.special_ad_categories,
            starts_at: self.starts_at,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
        })
    }
}
