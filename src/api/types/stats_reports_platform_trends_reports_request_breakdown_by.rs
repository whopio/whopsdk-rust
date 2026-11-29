pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PlatformTrendsReportsRequestBreakdownBy {
    BusinessType,
    IndustryType,
    ProductCategory,
    AccountCountry,
    CustomerCountry,
    OrderValueBand,
    CustomerAgeBand,
    OwnerAgeBand,
    BusinessAgeBand,
    ProductsPerBusinessBand,
    PaymentsPerCustomerBand,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PlatformTrendsReportsRequestBreakdownBy {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::BusinessType => serializer.serialize_str("business_type"),
            Self::IndustryType => serializer.serialize_str("industry_type"),
            Self::ProductCategory => serializer.serialize_str("product_category"),
            Self::AccountCountry => serializer.serialize_str("account_country"),
            Self::CustomerCountry => serializer.serialize_str("customer_country"),
            Self::OrderValueBand => serializer.serialize_str("order_value_band"),
            Self::CustomerAgeBand => serializer.serialize_str("customer_age_band"),
            Self::OwnerAgeBand => serializer.serialize_str("owner_age_band"),
            Self::BusinessAgeBand => serializer.serialize_str("business_age_band"),
            Self::ProductsPerBusinessBand => serializer.serialize_str("products_per_business_band"),
            Self::PaymentsPerCustomerBand => serializer.serialize_str("payments_per_customer_band"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PlatformTrendsReportsRequestBreakdownBy {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "business_type" => Ok(Self::BusinessType),
            "industry_type" => Ok(Self::IndustryType),
            "product_category" => Ok(Self::ProductCategory),
            "account_country" => Ok(Self::AccountCountry),
            "customer_country" => Ok(Self::CustomerCountry),
            "order_value_band" => Ok(Self::OrderValueBand),
            "customer_age_band" => Ok(Self::CustomerAgeBand),
            "owner_age_band" => Ok(Self::OwnerAgeBand),
            "business_age_band" => Ok(Self::BusinessAgeBand),
            "products_per_business_band" => Ok(Self::ProductsPerBusinessBand),
            "payments_per_customer_band" => Ok(Self::PaymentsPerCustomerBand),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PlatformTrendsReportsRequestBreakdownBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BusinessType => write!(f, "business_type"),
            Self::IndustryType => write!(f, "industry_type"),
            Self::ProductCategory => write!(f, "product_category"),
            Self::AccountCountry => write!(f, "account_country"),
            Self::CustomerCountry => write!(f, "customer_country"),
            Self::OrderValueBand => write!(f, "order_value_band"),
            Self::CustomerAgeBand => write!(f, "customer_age_band"),
            Self::OwnerAgeBand => write!(f, "owner_age_band"),
            Self::BusinessAgeBand => write!(f, "business_age_band"),
            Self::ProductsPerBusinessBand => write!(f, "products_per_business_band"),
            Self::PaymentsPerCustomerBand => write!(f, "payments_per_customer_band"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
