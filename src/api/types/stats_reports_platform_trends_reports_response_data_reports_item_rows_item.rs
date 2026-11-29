pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PlatformTrendsReportsResponseDataReportsItemRowsItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_country: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemAccountCountry>,
    /// Gross revenue per payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aov: Option<Money>,
    /// Average age in months of the businesses that sold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_business_age: Option<f64>,
    /// Average age in years of the paying customers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_customer_age: Option<f64>,
    /// Average age in years of those businesses' owners.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_owner_age: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_age_band:
        Option<PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessAgeBand>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_type: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessType>,
    /// Businesses with a paid payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub businesses: Option<i64>,
    /// Completed checkouts over checkouts, as a fraction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checkout_conversion: Option<f64>,
    /// Checkout sessions opened in the window, by the industry of the business selling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checkouts: Option<i64>,
    /// Of those checkouts, the ones that completed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_checkouts: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_age_band:
        Option<PlatformTrendsReportsResponseDataReportsItemRowsItemCustomerAgeBand>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_country:
        Option<PlatformTrendsReportsResponseDataReportsItemRowsItemCustomerCountry>,
    /// Distinct paying customers. A customer who pays in two groups counts in both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customers: Option<i64>,
    /// Paid sales, before refunds and fees, measured the way an account's gross revenue is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gross_revenue: Option<Money>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry_type: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryType>,
    /// Slug linking the row's `industry_type` with related industry types under other business types, such as trading courses and trading bots. Rides on `industry_type` rows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry_type_group:
        Option<PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeGroup>,
    /// The median paid volume per business that sold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub median_gross_revenue: Option<Money>,
    /// Businesses created in the window that also sold in it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_businesses: Option<i64>,
    /// Customers who joined Whop in the window and paid in it. A customer who pays in two groups counts in both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_customers: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_value_band:
        Option<PlatformTrendsReportsResponseDataReportsItemRowsItemOrderValueBand>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_age_band: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemOwnerAgeBand>,
    /// The 10th percentile of paid volume per business that sold.
    #[serde(rename = "p10_gross_revenue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p10gross_revenue: Option<Money>,
    /// The 25th percentile of paid volume per business that sold.
    #[serde(rename = "p25_gross_revenue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p25gross_revenue: Option<Money>,
    /// The 75th percentile of paid volume per business that sold.
    #[serde(rename = "p75_gross_revenue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p75gross_revenue: Option<Money>,
    /// The 90th percentile of paid volume per business that sold.
    #[serde(rename = "p90_gross_revenue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p90gross_revenue: Option<Money>,
    /// Of those checkouts, the ones where a payment was submitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_started: Option<i64>,
    /// Paid payments.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payments: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payments_per_customer_band:
        Option<PlatformTrendsReportsResponseDataReportsItemRowsItemPaymentsPerCustomerBand>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_category:
        Option<PlatformTrendsReportsResponseDataReportsItemRowsItemProductCategory>,
    /// Products with a paid payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products_per_business_band:
        Option<PlatformTrendsReportsResponseDataReportsItemRowsItemProductsPerBusinessBand>,
    /// Share of customers who paid more than once, as a fraction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat_rate: Option<f64>,
    /// Market opportunity score from 0 to 100. It weighs business earnings, businesses above $1,000 per month, customer growth, competition, and newcomers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whop_index: Option<i64>,
}

impl PlatformTrendsReportsResponseDataReportsItemRowsItem {
    pub fn builder() -> PlatformTrendsReportsResponseDataReportsItemRowsItemBuilder {
        <PlatformTrendsReportsResponseDataReportsItemRowsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlatformTrendsReportsResponseDataReportsItemRowsItemBuilder {
    account_country: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemAccountCountry>,
    aov: Option<Money>,
    avg_business_age: Option<f64>,
    avg_customer_age: Option<f64>,
    avg_owner_age: Option<f64>,
    business_age_band: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessAgeBand>,
    business_type: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessType>,
    businesses: Option<i64>,
    checkout_conversion: Option<f64>,
    checkouts: Option<i64>,
    completed_checkouts: Option<i64>,
    customer_age_band: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemCustomerAgeBand>,
    customer_country: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemCustomerCountry>,
    customers: Option<i64>,
    gross_revenue: Option<Money>,
    industry_type: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryType>,
    industry_type_group:
        Option<PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeGroup>,
    median_gross_revenue: Option<Money>,
    new_businesses: Option<i64>,
    new_customers: Option<i64>,
    order_value_band: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemOrderValueBand>,
    owner_age_band: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemOwnerAgeBand>,
    p10gross_revenue: Option<Money>,
    p25gross_revenue: Option<Money>,
    p75gross_revenue: Option<Money>,
    p90gross_revenue: Option<Money>,
    payment_started: Option<i64>,
    payments: Option<i64>,
    payments_per_customer_band:
        Option<PlatformTrendsReportsResponseDataReportsItemRowsItemPaymentsPerCustomerBand>,
    product_category: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemProductCategory>,
    products: Option<i64>,
    products_per_business_band:
        Option<PlatformTrendsReportsResponseDataReportsItemRowsItemProductsPerBusinessBand>,
    repeat_rate: Option<f64>,
    whop_index: Option<i64>,
}

impl PlatformTrendsReportsResponseDataReportsItemRowsItemBuilder {
    pub fn account_country(
        mut self,
        value: PlatformTrendsReportsResponseDataReportsItemRowsItemAccountCountry,
    ) -> Self {
        self.account_country = Some(value);
        self
    }

    pub fn aov(mut self, value: Money) -> Self {
        self.aov = Some(value);
        self
    }

    pub fn avg_business_age(mut self, value: f64) -> Self {
        self.avg_business_age = Some(value);
        self
    }

    pub fn avg_customer_age(mut self, value: f64) -> Self {
        self.avg_customer_age = Some(value);
        self
    }

    pub fn avg_owner_age(mut self, value: f64) -> Self {
        self.avg_owner_age = Some(value);
        self
    }

    pub fn business_age_band(
        mut self,
        value: PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessAgeBand,
    ) -> Self {
        self.business_age_band = Some(value);
        self
    }

    pub fn business_type(
        mut self,
        value: PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessType,
    ) -> Self {
        self.business_type = Some(value);
        self
    }

    pub fn businesses(mut self, value: i64) -> Self {
        self.businesses = Some(value);
        self
    }

    pub fn checkout_conversion(mut self, value: f64) -> Self {
        self.checkout_conversion = Some(value);
        self
    }

    pub fn checkouts(mut self, value: i64) -> Self {
        self.checkouts = Some(value);
        self
    }

    pub fn completed_checkouts(mut self, value: i64) -> Self {
        self.completed_checkouts = Some(value);
        self
    }

    pub fn customer_age_band(
        mut self,
        value: PlatformTrendsReportsResponseDataReportsItemRowsItemCustomerAgeBand,
    ) -> Self {
        self.customer_age_band = Some(value);
        self
    }

    pub fn customer_country(
        mut self,
        value: PlatformTrendsReportsResponseDataReportsItemRowsItemCustomerCountry,
    ) -> Self {
        self.customer_country = Some(value);
        self
    }

    pub fn customers(mut self, value: i64) -> Self {
        self.customers = Some(value);
        self
    }

    pub fn gross_revenue(mut self, value: Money) -> Self {
        self.gross_revenue = Some(value);
        self
    }

    pub fn industry_type(
        mut self,
        value: PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryType,
    ) -> Self {
        self.industry_type = Some(value);
        self
    }

    pub fn industry_type_group(
        mut self,
        value: PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryTypeGroup,
    ) -> Self {
        self.industry_type_group = Some(value);
        self
    }

    pub fn median_gross_revenue(mut self, value: Money) -> Self {
        self.median_gross_revenue = Some(value);
        self
    }

    pub fn new_businesses(mut self, value: i64) -> Self {
        self.new_businesses = Some(value);
        self
    }

    pub fn new_customers(mut self, value: i64) -> Self {
        self.new_customers = Some(value);
        self
    }

    pub fn order_value_band(
        mut self,
        value: PlatformTrendsReportsResponseDataReportsItemRowsItemOrderValueBand,
    ) -> Self {
        self.order_value_band = Some(value);
        self
    }

    pub fn owner_age_band(
        mut self,
        value: PlatformTrendsReportsResponseDataReportsItemRowsItemOwnerAgeBand,
    ) -> Self {
        self.owner_age_band = Some(value);
        self
    }

    pub fn p10gross_revenue(mut self, value: Money) -> Self {
        self.p10gross_revenue = Some(value);
        self
    }

    pub fn p25gross_revenue(mut self, value: Money) -> Self {
        self.p25gross_revenue = Some(value);
        self
    }

    pub fn p75gross_revenue(mut self, value: Money) -> Self {
        self.p75gross_revenue = Some(value);
        self
    }

    pub fn p90gross_revenue(mut self, value: Money) -> Self {
        self.p90gross_revenue = Some(value);
        self
    }

    pub fn payment_started(mut self, value: i64) -> Self {
        self.payment_started = Some(value);
        self
    }

    pub fn payments(mut self, value: i64) -> Self {
        self.payments = Some(value);
        self
    }

    pub fn payments_per_customer_band(
        mut self,
        value: PlatformTrendsReportsResponseDataReportsItemRowsItemPaymentsPerCustomerBand,
    ) -> Self {
        self.payments_per_customer_band = Some(value);
        self
    }

    pub fn product_category(
        mut self,
        value: PlatformTrendsReportsResponseDataReportsItemRowsItemProductCategory,
    ) -> Self {
        self.product_category = Some(value);
        self
    }

    pub fn products(mut self, value: i64) -> Self {
        self.products = Some(value);
        self
    }

    pub fn products_per_business_band(
        mut self,
        value: PlatformTrendsReportsResponseDataReportsItemRowsItemProductsPerBusinessBand,
    ) -> Self {
        self.products_per_business_band = Some(value);
        self
    }

    pub fn repeat_rate(mut self, value: f64) -> Self {
        self.repeat_rate = Some(value);
        self
    }

    pub fn whop_index(mut self, value: i64) -> Self {
        self.whop_index = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PlatformTrendsReportsResponseDataReportsItemRowsItem`].
    pub fn build(self) -> Result<PlatformTrendsReportsResponseDataReportsItemRowsItem, BuildError> {
        Ok(PlatformTrendsReportsResponseDataReportsItemRowsItem {
            account_country: self.account_country,
            aov: self.aov,
            avg_business_age: self.avg_business_age,
            avg_customer_age: self.avg_customer_age,
            avg_owner_age: self.avg_owner_age,
            business_age_band: self.business_age_band,
            business_type: self.business_type,
            businesses: self.businesses,
            checkout_conversion: self.checkout_conversion,
            checkouts: self.checkouts,
            completed_checkouts: self.completed_checkouts,
            customer_age_band: self.customer_age_band,
            customer_country: self.customer_country,
            customers: self.customers,
            gross_revenue: self.gross_revenue,
            industry_type: self.industry_type,
            industry_type_group: self.industry_type_group,
            median_gross_revenue: self.median_gross_revenue,
            new_businesses: self.new_businesses,
            new_customers: self.new_customers,
            order_value_band: self.order_value_band,
            owner_age_band: self.owner_age_band,
            p10gross_revenue: self.p10gross_revenue,
            p25gross_revenue: self.p25gross_revenue,
            p75gross_revenue: self.p75gross_revenue,
            p90gross_revenue: self.p90gross_revenue,
            payment_started: self.payment_started,
            payments: self.payments,
            payments_per_customer_band: self.payments_per_customer_band,
            product_category: self.product_category,
            products: self.products,
            products_per_business_band: self.products_per_business_band,
            repeat_rate: self.repeat_rate,
            whop_index: self.whop_index,
        })
    }
}
