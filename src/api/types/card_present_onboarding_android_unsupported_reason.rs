pub use crate::prelude::*;

/// Why the status is `unsupported`. `country_unsupported`: Tap to Pay on Android is not offered in `business_country`. `business_country_mismatch`: the payment account cannot take in-person payments at a business address in `business_country`. `account_unsupported`: the account or its payment account does not allow it. Null when the status is not `unsupported`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CardPresentOnboardingAndroidUnsupportedReason {
    CountryUnsupported,
    BusinessCountryMismatch,
    AccountUnsupported,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CardPresentOnboardingAndroidUnsupportedReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::CountryUnsupported => serializer.serialize_str("country_unsupported"),
            Self::BusinessCountryMismatch => serializer.serialize_str("business_country_mismatch"),
            Self::AccountUnsupported => serializer.serialize_str("account_unsupported"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CardPresentOnboardingAndroidUnsupportedReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "country_unsupported" => Ok(Self::CountryUnsupported),
            "business_country_mismatch" => Ok(Self::BusinessCountryMismatch),
            "account_unsupported" => Ok(Self::AccountUnsupported),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CardPresentOnboardingAndroidUnsupportedReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CountryUnsupported => write!(f, "country_unsupported"),
            Self::BusinessCountryMismatch => write!(f, "business_country_mismatch"),
            Self::AccountUnsupported => write!(f, "account_unsupported"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
