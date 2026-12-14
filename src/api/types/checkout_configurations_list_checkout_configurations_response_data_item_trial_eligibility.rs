pub use crate::prelude::*;

/// Free trial eligibility for the checkout variant. `once_per_variant` skips the trial if the buyer previously held the variant. `always` applies the configured trial regardless of buyer history.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ListCheckoutConfigurationsResponseDataItemTrialEligibility {
    OncePerVariant,
    Always,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ListCheckoutConfigurationsResponseDataItemTrialEligibility {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::OncePerVariant => serializer.serialize_str("once_per_variant"),
            Self::Always => serializer.serialize_str("always"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ListCheckoutConfigurationsResponseDataItemTrialEligibility {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "once_per_variant" => Ok(Self::OncePerVariant),
            "always" => Ok(Self::Always),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ListCheckoutConfigurationsResponseDataItemTrialEligibility {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OncePerVariant => write!(f, "once_per_variant"),
            Self::Always => write!(f, "always"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
