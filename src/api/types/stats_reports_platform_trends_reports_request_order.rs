pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PlatformTrendsReportsRequestOrder {
    GrossRevenue,
    Businesses,
    Products,
    Payments,
    Customers,
    Aov,
    RepeatRate,
    MedianGrossRevenue,
    NewBusinesses,
    NewCustomers,
    AvgBusinessAge,
    AvgOwnerAge,
    AvgCustomerAge,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PlatformTrendsReportsRequestOrder {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::GrossRevenue => serializer.serialize_str("gross_revenue"),
            Self::Businesses => serializer.serialize_str("businesses"),
            Self::Products => serializer.serialize_str("products"),
            Self::Payments => serializer.serialize_str("payments"),
            Self::Customers => serializer.serialize_str("customers"),
            Self::Aov => serializer.serialize_str("aov"),
            Self::RepeatRate => serializer.serialize_str("repeat_rate"),
            Self::MedianGrossRevenue => serializer.serialize_str("median_gross_revenue"),
            Self::NewBusinesses => serializer.serialize_str("new_businesses"),
            Self::NewCustomers => serializer.serialize_str("new_customers"),
            Self::AvgBusinessAge => serializer.serialize_str("avg_business_age"),
            Self::AvgOwnerAge => serializer.serialize_str("avg_owner_age"),
            Self::AvgCustomerAge => serializer.serialize_str("avg_customer_age"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PlatformTrendsReportsRequestOrder {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "gross_revenue" => Ok(Self::GrossRevenue),
            "businesses" => Ok(Self::Businesses),
            "products" => Ok(Self::Products),
            "payments" => Ok(Self::Payments),
            "customers" => Ok(Self::Customers),
            "aov" => Ok(Self::Aov),
            "repeat_rate" => Ok(Self::RepeatRate),
            "median_gross_revenue" => Ok(Self::MedianGrossRevenue),
            "new_businesses" => Ok(Self::NewBusinesses),
            "new_customers" => Ok(Self::NewCustomers),
            "avg_business_age" => Ok(Self::AvgBusinessAge),
            "avg_owner_age" => Ok(Self::AvgOwnerAge),
            "avg_customer_age" => Ok(Self::AvgCustomerAge),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PlatformTrendsReportsRequestOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GrossRevenue => write!(f, "gross_revenue"),
            Self::Businesses => write!(f, "businesses"),
            Self::Products => write!(f, "products"),
            Self::Payments => write!(f, "payments"),
            Self::Customers => write!(f, "customers"),
            Self::Aov => write!(f, "aov"),
            Self::RepeatRate => write!(f, "repeat_rate"),
            Self::MedianGrossRevenue => write!(f, "median_gross_revenue"),
            Self::NewBusinesses => write!(f, "new_businesses"),
            Self::NewCustomers => write!(f, "new_customers"),
            Self::AvgBusinessAge => write!(f, "avg_business_age"),
            Self::AvgOwnerAge => write!(f, "avg_owner_age"),
            Self::AvgCustomerAge => write!(f, "avg_customer_age"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
