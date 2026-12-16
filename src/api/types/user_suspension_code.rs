pub use crate::prelude::*;

/// Why Whop suspended the user's account. Populated only on the self view (retrieved with the reserved id `me`) for callers with the `user:email:read` scope. `null` otherwise, when the account is not suspended, or when the suspension has no current code.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UserSuspensionCode {
    FraudulentActivity,
    UnauthorizedPayments,
    PreviousFraudSuspension,
    ProhibitedBusinessCategory,
    UnverifiableBusiness,
    UnverifiableFulfillment,
    Sanctions,
    UnsupportedJurisdiction,
    ProhibitedContent,
    IntellectualPropertyInfringement,
    ScammingOrDeceptivePractices,
    ExcessiveDisputeRate,
    TaxAuthorityOrder,
    PlatformRequest,
    FormerEmployee,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UserSuspensionCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::FraudulentActivity => serializer.serialize_str("fraudulent_activity"),
            Self::UnauthorizedPayments => serializer.serialize_str("unauthorized_payments"),
            Self::PreviousFraudSuspension => serializer.serialize_str("previous_fraud_suspension"),
            Self::ProhibitedBusinessCategory => {
                serializer.serialize_str("prohibited_business_category")
            }
            Self::UnverifiableBusiness => serializer.serialize_str("unverifiable_business"),
            Self::UnverifiableFulfillment => serializer.serialize_str("unverifiable_fulfillment"),
            Self::Sanctions => serializer.serialize_str("sanctions"),
            Self::UnsupportedJurisdiction => serializer.serialize_str("unsupported_jurisdiction"),
            Self::ProhibitedContent => serializer.serialize_str("prohibited_content"),
            Self::IntellectualPropertyInfringement => {
                serializer.serialize_str("intellectual_property_infringement")
            }
            Self::ScammingOrDeceptivePractices => {
                serializer.serialize_str("scamming_or_deceptive_practices")
            }
            Self::ExcessiveDisputeRate => serializer.serialize_str("excessive_dispute_rate"),
            Self::TaxAuthorityOrder => serializer.serialize_str("tax_authority_order"),
            Self::PlatformRequest => serializer.serialize_str("platform_request"),
            Self::FormerEmployee => serializer.serialize_str("former_employee"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UserSuspensionCode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "fraudulent_activity" => Ok(Self::FraudulentActivity),
            "unauthorized_payments" => Ok(Self::UnauthorizedPayments),
            "previous_fraud_suspension" => Ok(Self::PreviousFraudSuspension),
            "prohibited_business_category" => Ok(Self::ProhibitedBusinessCategory),
            "unverifiable_business" => Ok(Self::UnverifiableBusiness),
            "unverifiable_fulfillment" => Ok(Self::UnverifiableFulfillment),
            "sanctions" => Ok(Self::Sanctions),
            "unsupported_jurisdiction" => Ok(Self::UnsupportedJurisdiction),
            "prohibited_content" => Ok(Self::ProhibitedContent),
            "intellectual_property_infringement" => Ok(Self::IntellectualPropertyInfringement),
            "scamming_or_deceptive_practices" => Ok(Self::ScammingOrDeceptivePractices),
            "excessive_dispute_rate" => Ok(Self::ExcessiveDisputeRate),
            "tax_authority_order" => Ok(Self::TaxAuthorityOrder),
            "platform_request" => Ok(Self::PlatformRequest),
            "former_employee" => Ok(Self::FormerEmployee),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UserSuspensionCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FraudulentActivity => write!(f, "fraudulent_activity"),
            Self::UnauthorizedPayments => write!(f, "unauthorized_payments"),
            Self::PreviousFraudSuspension => write!(f, "previous_fraud_suspension"),
            Self::ProhibitedBusinessCategory => write!(f, "prohibited_business_category"),
            Self::UnverifiableBusiness => write!(f, "unverifiable_business"),
            Self::UnverifiableFulfillment => write!(f, "unverifiable_fulfillment"),
            Self::Sanctions => write!(f, "sanctions"),
            Self::UnsupportedJurisdiction => write!(f, "unsupported_jurisdiction"),
            Self::ProhibitedContent => write!(f, "prohibited_content"),
            Self::IntellectualPropertyInfringement => {
                write!(f, "intellectual_property_infringement")
            }
            Self::ScammingOrDeceptivePractices => write!(f, "scamming_or_deceptive_practices"),
            Self::ExcessiveDisputeRate => write!(f, "excessive_dispute_rate"),
            Self::TaxAuthorityOrder => write!(f, "tax_authority_order"),
            Self::PlatformRequest => write!(f, "platform_request"),
            Self::FormerEmployee => write!(f, "former_employee"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
