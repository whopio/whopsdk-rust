pub use crate::prelude::*;

/// Whether the account can collect in-person payments. `active`: the account can collect. `needs_onboarding`: the account is eligible but not enabled, so request onboarding. `pending`: onboarding was requested and Whop is still enabling card payments on the account. `unsupported`: the country, the account state, or the payment account does not allow it.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CardPresentOnboardingAndroidStatus {
    Unsupported,
    NeedsOnboarding,
    Pending,
    Active,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CardPresentOnboardingAndroidStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Unsupported => serializer.serialize_str("unsupported"),
            Self::NeedsOnboarding => serializer.serialize_str("needs_onboarding"),
            Self::Pending => serializer.serialize_str("pending"),
            Self::Active => serializer.serialize_str("active"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CardPresentOnboardingAndroidStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "unsupported" => Ok(Self::Unsupported),
            "needs_onboarding" => Ok(Self::NeedsOnboarding),
            "pending" => Ok(Self::Pending),
            "active" => Ok(Self::Active),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CardPresentOnboardingAndroidStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported => write!(f, "unsupported"),
            Self::NeedsOnboarding => write!(f, "needs_onboarding"),
            Self::Pending => write!(f, "pending"),
            Self::Active => write!(f, "active"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
