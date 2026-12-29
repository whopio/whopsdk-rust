pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PostAdCampaignPaymentFailedPayloadData {
    /// The business running this campaign, with the name and logo its ads show.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<StorefrontAccount>,
    #[serde(default)]
    pub account_ads_certifications: Vec<AdsCertification>,
    /// Deprecated: has no effect. An ad that another user adds to this campaign waits for the business's approval.
    #[serde(default)]
    pub allows_optimizations: bool,
    /// How a campaign with its own budget bids. `minimum_cost` gets the most results for the budget. `average_target` is a cost cap: it holds the average cost per result to `desired_cost_per_result`. `maximum_target` is a bid cap: it never bids more than `desired_cost_per_result`. `null` when `budget_optimization` is `ad_group`, where each ad group bids by its own `bid_type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bid_type: Option<PostAdCampaignPaymentFailedPayloadDataBidType>,
    /// The campaign's budget in USD, which is what it is stored and billed in. `null` when each ad group sets its own budget instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub budget_amount: Option<f64>,
    /// The same budget stated in `budget_currency` at today's exchange rate, for display in the account's ads reporting currency. `null` when `budget_amount` is.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub budget_amount_local: Option<f64>,
    /// The ISO 4217 code `budget_amount_local` is in: the account's `ads_reporting_currency` preference. `usd` unless the account changed it.
    #[serde(default)]
    pub budget_currency: String,
    /// Which level owns the budget: the whole campaign (`ad_campaign`) or each ad group individually (`ad_group`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget_optimization: Option<PostAdCampaignPaymentFailedPayloadDataBudgetOptimization>,
    /// Whether `budget_amount` is spent per day (`daily`) or over the campaign's full run (`lifetime`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget_type: Option<PostAdCampaignPaymentFailedPayloadDataBudgetType>,
    /// The type of campaign. It can't change after the campaign is created.
    pub campaign_type: PostAdCampaignPaymentFailedPayloadDataCampaignType,
    /// When the campaign was created, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// Hours the campaign runs in each week, keyed by day, in the account's scheduling time zone. Whop turns the campaign off outside these hours and on again inside them. Days it doesn't run are omitted. `null` when it runs at every hour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_schedule: Option<AdGroupDeliverySchedule>,
    /// Whether the campaign's ads are delivering right now, and if not, why. Content review is in_review; a campaign waiting to start is processing. Account billing failures set payment_failed without changing the configured status. Successful payment retry clears that block and recalculates delivery. When several states apply at once, the highest-precedence one is returned.
    pub delivery_status: PostAdCampaignPaymentFailedPayloadDataDeliveryStatus,
    /// The cost per result, in USD, the advertiser wants this campaign to achieve. A target only, unless `bid_type` makes it a cost cap or a bid cap. An ad group's own `desired_cost_per_result` overrides it. For an `awareness` campaign, it's the cost per 1,000 impressions. `null` when no target is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desired_cost_per_result: Option<f64>,
    /// The campaign's daily budget in USD. It is the sum of its active ad groups' daily budgets, or the campaign's own daily budget when no ad group sets one. `null` when no daily budget is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub effective_budget_amount: Option<f64>,
    /// When the campaign stops delivering, as an ISO 8601 timestamp. `null` when it runs until paused, or when its ad groups set their own schedule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<String>,
    /// Unique identifier for the ad campaign, prefixed `adcamp_`.
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub issues: Vec<AdPlatformIssue>,
    /// When the campaign next turns on or off for its `delivery_schedule`, as an ISO 8601 timestamp. While it's off, `delivery_status` is `off_schedule` and Whop pauses the campaign. `null` when it has no schedule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_schedule_change_at: Option<String>,
    /// The goal the campaign optimizes toward. `awareness` optimizes for impressions. `engagement` appears only on campaigns created before it was retired.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub objective: Option<PostAdCampaignPaymentFailedPayloadDataObjective>,
    #[serde(default)]
    pub special_ad_categories: Vec<PostAdCampaignPaymentFailedPayloadDataSpecialAdCategoriesItem>,
    /// When the campaign starts delivering, as an ISO 8601 timestamp. `null` when it starts as soon as it launches, or when its ad groups set their own schedule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<String>,
    /// The configured lifecycle status of the ad campaign. Billing failures preserve active or paused here and set delivery_status to payment_failed.
    pub status: PostAdCampaignPaymentFailedPayloadDataStatus,
    /// The desired cost per result for `target_result_event`, in USD. For `impressions`, it's the cost per 1,000 impressions. `null` when none is set or the ad groups set different ones.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub target_cost_per_result: Option<f64>,
    /// The event `target_cost_per_result` is priced per, such as `purchase` or `lead`. `null` when the campaign has no single goal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_result_event: Option<String>,
    /// Display name of the ad campaign.
    #[serde(default)]
    pub title: String,
    /// When the campaign was last updated, as an ISO 8601 timestamp.
    #[serde(default)]
    pub updated_at: String,
}

impl PostAdCampaignPaymentFailedPayloadData {
    pub fn builder() -> PostAdCampaignPaymentFailedPayloadDataBuilder {
        <PostAdCampaignPaymentFailedPayloadDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostAdCampaignPaymentFailedPayloadDataBuilder {
    account: Option<StorefrontAccount>,
    account_ads_certifications: Option<Vec<AdsCertification>>,
    allows_optimizations: Option<bool>,
    bid_type: Option<PostAdCampaignPaymentFailedPayloadDataBidType>,
    budget_amount: Option<f64>,
    budget_amount_local: Option<f64>,
    budget_currency: Option<String>,
    budget_optimization: Option<PostAdCampaignPaymentFailedPayloadDataBudgetOptimization>,
    budget_type: Option<PostAdCampaignPaymentFailedPayloadDataBudgetType>,
    campaign_type: Option<PostAdCampaignPaymentFailedPayloadDataCampaignType>,
    created_at: Option<String>,
    delivery_schedule: Option<AdGroupDeliverySchedule>,
    delivery_status: Option<PostAdCampaignPaymentFailedPayloadDataDeliveryStatus>,
    desired_cost_per_result: Option<f64>,
    effective_budget_amount: Option<f64>,
    ends_at: Option<String>,
    id: Option<String>,
    issues: Option<Vec<AdPlatformIssue>>,
    next_schedule_change_at: Option<String>,
    objective: Option<PostAdCampaignPaymentFailedPayloadDataObjective>,
    special_ad_categories:
        Option<Vec<PostAdCampaignPaymentFailedPayloadDataSpecialAdCategoriesItem>>,
    starts_at: Option<String>,
    status: Option<PostAdCampaignPaymentFailedPayloadDataStatus>,
    target_cost_per_result: Option<f64>,
    target_result_event: Option<String>,
    title: Option<String>,
    updated_at: Option<String>,
}

impl PostAdCampaignPaymentFailedPayloadDataBuilder {
    pub fn account(mut self, value: StorefrontAccount) -> Self {
        self.account = Some(value);
        self
    }

    pub fn account_ads_certifications(mut self, value: Vec<AdsCertification>) -> Self {
        self.account_ads_certifications = Some(value);
        self
    }

    pub fn allows_optimizations(mut self, value: bool) -> Self {
        self.allows_optimizations = Some(value);
        self
    }

    pub fn bid_type(mut self, value: PostAdCampaignPaymentFailedPayloadDataBidType) -> Self {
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

    pub fn budget_currency(mut self, value: impl Into<String>) -> Self {
        self.budget_currency = Some(value.into());
        self
    }

    pub fn budget_optimization(
        mut self,
        value: PostAdCampaignPaymentFailedPayloadDataBudgetOptimization,
    ) -> Self {
        self.budget_optimization = Some(value);
        self
    }

    pub fn budget_type(mut self, value: PostAdCampaignPaymentFailedPayloadDataBudgetType) -> Self {
        self.budget_type = Some(value);
        self
    }

    pub fn campaign_type(
        mut self,
        value: PostAdCampaignPaymentFailedPayloadDataCampaignType,
    ) -> Self {
        self.campaign_type = Some(value);
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn delivery_schedule(mut self, value: AdGroupDeliverySchedule) -> Self {
        self.delivery_schedule = Some(value);
        self
    }

    pub fn delivery_status(
        mut self,
        value: PostAdCampaignPaymentFailedPayloadDataDeliveryStatus,
    ) -> Self {
        self.delivery_status = Some(value);
        self
    }

    pub fn desired_cost_per_result(mut self, value: f64) -> Self {
        self.desired_cost_per_result = Some(value);
        self
    }

    pub fn effective_budget_amount(mut self, value: f64) -> Self {
        self.effective_budget_amount = Some(value);
        self
    }

    pub fn ends_at(mut self, value: impl Into<String>) -> Self {
        self.ends_at = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn issues(mut self, value: Vec<AdPlatformIssue>) -> Self {
        self.issues = Some(value);
        self
    }

    pub fn next_schedule_change_at(mut self, value: impl Into<String>) -> Self {
        self.next_schedule_change_at = Some(value.into());
        self
    }

    pub fn objective(mut self, value: PostAdCampaignPaymentFailedPayloadDataObjective) -> Self {
        self.objective = Some(value);
        self
    }

    pub fn special_ad_categories(
        mut self,
        value: Vec<PostAdCampaignPaymentFailedPayloadDataSpecialAdCategoriesItem>,
    ) -> Self {
        self.special_ad_categories = Some(value);
        self
    }

    pub fn starts_at(mut self, value: impl Into<String>) -> Self {
        self.starts_at = Some(value.into());
        self
    }

    pub fn status(mut self, value: PostAdCampaignPaymentFailedPayloadDataStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn target_cost_per_result(mut self, value: f64) -> Self {
        self.target_cost_per_result = Some(value);
        self
    }

    pub fn target_result_event(mut self, value: impl Into<String>) -> Self {
        self.target_result_event = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PostAdCampaignPaymentFailedPayloadData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_ads_certifications`](PostAdCampaignPaymentFailedPayloadDataBuilder::account_ads_certifications)
    /// - [`allows_optimizations`](PostAdCampaignPaymentFailedPayloadDataBuilder::allows_optimizations)
    /// - [`budget_currency`](PostAdCampaignPaymentFailedPayloadDataBuilder::budget_currency)
    /// - [`campaign_type`](PostAdCampaignPaymentFailedPayloadDataBuilder::campaign_type)
    /// - [`created_at`](PostAdCampaignPaymentFailedPayloadDataBuilder::created_at)
    /// - [`delivery_status`](PostAdCampaignPaymentFailedPayloadDataBuilder::delivery_status)
    /// - [`id`](PostAdCampaignPaymentFailedPayloadDataBuilder::id)
    /// - [`issues`](PostAdCampaignPaymentFailedPayloadDataBuilder::issues)
    /// - [`special_ad_categories`](PostAdCampaignPaymentFailedPayloadDataBuilder::special_ad_categories)
    /// - [`status`](PostAdCampaignPaymentFailedPayloadDataBuilder::status)
    /// - [`title`](PostAdCampaignPaymentFailedPayloadDataBuilder::title)
    /// - [`updated_at`](PostAdCampaignPaymentFailedPayloadDataBuilder::updated_at)
    pub fn build(self) -> Result<PostAdCampaignPaymentFailedPayloadData, BuildError> {
        Ok(PostAdCampaignPaymentFailedPayloadData {
            account: self.account,
            account_ads_certifications: self
                .account_ads_certifications
                .ok_or_else(|| BuildError::missing_field("account_ads_certifications"))?,
            allows_optimizations: self
                .allows_optimizations
                .ok_or_else(|| BuildError::missing_field("allows_optimizations"))?,
            bid_type: self.bid_type,
            budget_amount: self.budget_amount,
            budget_amount_local: self.budget_amount_local,
            budget_currency: self
                .budget_currency
                .ok_or_else(|| BuildError::missing_field("budget_currency"))?,
            budget_optimization: self.budget_optimization,
            budget_type: self.budget_type,
            campaign_type: self
                .campaign_type
                .ok_or_else(|| BuildError::missing_field("campaign_type"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            delivery_schedule: self.delivery_schedule,
            delivery_status: self
                .delivery_status
                .ok_or_else(|| BuildError::missing_field("delivery_status"))?,
            desired_cost_per_result: self.desired_cost_per_result,
            effective_budget_amount: self.effective_budget_amount,
            ends_at: self.ends_at,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            issues: self
                .issues
                .ok_or_else(|| BuildError::missing_field("issues"))?,
            next_schedule_change_at: self.next_schedule_change_at,
            objective: self.objective,
            special_ad_categories: self
                .special_ad_categories
                .ok_or_else(|| BuildError::missing_field("special_ad_categories"))?,
            starts_at: self.starts_at,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            target_cost_per_result: self.target_cost_per_result,
            target_result_event: self.target_result_event,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
        })
    }
}
