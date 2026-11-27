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
    pub business_type: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessType>,
    /// Businesses with a paid payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub businesses: Option<i64>,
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
    /// The median paid volume per business that sold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub median_gross_revenue: Option<Money>,
    /// Businesses created in the window that also sold in it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_businesses: Option<i64>,
    /// Customers who joined Whop in the window and paid in it. A customer who pays in two groups counts in both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_customers: Option<i64>,
    /// Paid payments.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payments: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_category:
        Option<PlatformTrendsReportsResponseDataReportsItemRowsItemProductCategory>,
    /// Products with a paid payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<i64>,
    /// Share of customers who paid more than once, as a fraction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat_rate: Option<f64>,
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
    business_type: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemBusinessType>,
    businesses: Option<i64>,
    customer_country: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemCustomerCountry>,
    customers: Option<i64>,
    gross_revenue: Option<Money>,
    industry_type: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemIndustryType>,
    median_gross_revenue: Option<Money>,
    new_businesses: Option<i64>,
    new_customers: Option<i64>,
    payments: Option<i64>,
    product_category: Option<PlatformTrendsReportsResponseDataReportsItemRowsItemProductCategory>,
    products: Option<i64>,
    repeat_rate: Option<f64>,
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

    pub fn payments(mut self, value: i64) -> Self {
        self.payments = Some(value);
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

    pub fn repeat_rate(mut self, value: f64) -> Self {
        self.repeat_rate = Some(value);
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
            business_type: self.business_type,
            businesses: self.businesses,
            customer_country: self.customer_country,
            customers: self.customers,
            gross_revenue: self.gross_revenue,
            industry_type: self.industry_type,
            median_gross_revenue: self.median_gross_revenue,
            new_businesses: self.new_businesses,
            new_customers: self.new_customers,
            payments: self.payments,
            product_category: self.product_category,
            products: self.products,
            repeat_rate: self.repeat_rate,
        })
    }
}
