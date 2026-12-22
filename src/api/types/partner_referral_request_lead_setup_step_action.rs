pub use crate::prelude::*;

/// The setup step. `kyc` is identity or business verification. `checkout_limit` is a higher checkout price limit.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PartnerReferralRequestLeadSetupStepAction {
    Kyc,
    CheckoutLimit,
    Financing,
    Card,
    Ads,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PartnerReferralRequestLeadSetupStepAction {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Kyc => serializer.serialize_str("kyc"),
            Self::CheckoutLimit => serializer.serialize_str("checkout_limit"),
            Self::Financing => serializer.serialize_str("financing"),
            Self::Card => serializer.serialize_str("card"),
            Self::Ads => serializer.serialize_str("ads"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PartnerReferralRequestLeadSetupStepAction {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "kyc" => Ok(Self::Kyc),
            "checkout_limit" => Ok(Self::CheckoutLimit),
            "financing" => Ok(Self::Financing),
            "card" => Ok(Self::Card),
            "ads" => Ok(Self::Ads),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PartnerReferralRequestLeadSetupStepAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Kyc => write!(f, "kyc"),
            Self::CheckoutLimit => write!(f, "checkout_limit"),
            Self::Financing => write!(f, "financing"),
            Self::Card => write!(f, "card"),
            Self::Ads => write!(f, "ads"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
