pub use crate::prelude::*;

/// The payment attribute this condition reads. A rule that reads `user_age_hours` must also have a condition on a different field.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ReplacePaymentRulesRequestConditionsAllItemField {
    RiskScore,
    AmountInUsd,
    CardCountry,
    CardBrand,
    CardFunding,
    CardBin,
    CardCurrencyMatch,
    BillingCountry,
    BillingPostalCode,
    BillingCity,
    BillingStreet,
    CustomerEmail,
    EmailDomain,
    UserAgeHours,
    IpAddress,
    IpCountry,
    AvsCheck,
    CvvCheck,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ReplacePaymentRulesRequestConditionsAllItemField {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::RiskScore => serializer.serialize_str("risk_score"),
            Self::AmountInUsd => serializer.serialize_str("amount_in_usd"),
            Self::CardCountry => serializer.serialize_str("card_country"),
            Self::CardBrand => serializer.serialize_str("card_brand"),
            Self::CardFunding => serializer.serialize_str("card_funding"),
            Self::CardBin => serializer.serialize_str("card_bin"),
            Self::CardCurrencyMatch => serializer.serialize_str("card_currency_match"),
            Self::BillingCountry => serializer.serialize_str("billing_country"),
            Self::BillingPostalCode => serializer.serialize_str("billing_postal_code"),
            Self::BillingCity => serializer.serialize_str("billing_city"),
            Self::BillingStreet => serializer.serialize_str("billing_street"),
            Self::CustomerEmail => serializer.serialize_str("customer_email"),
            Self::EmailDomain => serializer.serialize_str("email_domain"),
            Self::UserAgeHours => serializer.serialize_str("user_age_hours"),
            Self::IpAddress => serializer.serialize_str("ip_address"),
            Self::IpCountry => serializer.serialize_str("ip_country"),
            Self::AvsCheck => serializer.serialize_str("avs_check"),
            Self::CvvCheck => serializer.serialize_str("cvv_check"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ReplacePaymentRulesRequestConditionsAllItemField {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "risk_score" => Ok(Self::RiskScore),
            "amount_in_usd" => Ok(Self::AmountInUsd),
            "card_country" => Ok(Self::CardCountry),
            "card_brand" => Ok(Self::CardBrand),
            "card_funding" => Ok(Self::CardFunding),
            "card_bin" => Ok(Self::CardBin),
            "card_currency_match" => Ok(Self::CardCurrencyMatch),
            "billing_country" => Ok(Self::BillingCountry),
            "billing_postal_code" => Ok(Self::BillingPostalCode),
            "billing_city" => Ok(Self::BillingCity),
            "billing_street" => Ok(Self::BillingStreet),
            "customer_email" => Ok(Self::CustomerEmail),
            "email_domain" => Ok(Self::EmailDomain),
            "user_age_hours" => Ok(Self::UserAgeHours),
            "ip_address" => Ok(Self::IpAddress),
            "ip_country" => Ok(Self::IpCountry),
            "avs_check" => Ok(Self::AvsCheck),
            "cvv_check" => Ok(Self::CvvCheck),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ReplacePaymentRulesRequestConditionsAllItemField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RiskScore => write!(f, "risk_score"),
            Self::AmountInUsd => write!(f, "amount_in_usd"),
            Self::CardCountry => write!(f, "card_country"),
            Self::CardBrand => write!(f, "card_brand"),
            Self::CardFunding => write!(f, "card_funding"),
            Self::CardBin => write!(f, "card_bin"),
            Self::CardCurrencyMatch => write!(f, "card_currency_match"),
            Self::BillingCountry => write!(f, "billing_country"),
            Self::BillingPostalCode => write!(f, "billing_postal_code"),
            Self::BillingCity => write!(f, "billing_city"),
            Self::BillingStreet => write!(f, "billing_street"),
            Self::CustomerEmail => write!(f, "customer_email"),
            Self::EmailDomain => write!(f, "email_domain"),
            Self::UserAgeHours => write!(f, "user_age_hours"),
            Self::IpAddress => write!(f, "ip_address"),
            Self::IpCountry => write!(f, "ip_country"),
            Self::AvsCheck => write!(f, "avs_check"),
            Self::CvvCheck => write!(f, "cvv_check"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
