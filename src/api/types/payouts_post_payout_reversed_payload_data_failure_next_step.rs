pub use crate::prelude::*;

/// What to do before a new payout can succeed. `withdraw_again` means that the payout method needs no change. `null` when the failure has no code from the error catalog, or when the account owner canceled the payout.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PostPayoutReversedPayloadDataFailureNextStep {
    UpdatePayoutMethod,
    UseAnotherPayoutMethod,
    CompleteVerification,
    WithdrawAgain,
    ContactBank,
    ContactSupport,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PostPayoutReversedPayloadDataFailureNextStep {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::UpdatePayoutMethod => serializer.serialize_str("update_payout_method"),
            Self::UseAnotherPayoutMethod => serializer.serialize_str("use_another_payout_method"),
            Self::CompleteVerification => serializer.serialize_str("complete_verification"),
            Self::WithdrawAgain => serializer.serialize_str("withdraw_again"),
            Self::ContactBank => serializer.serialize_str("contact_bank"),
            Self::ContactSupport => serializer.serialize_str("contact_support"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PostPayoutReversedPayloadDataFailureNextStep {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "update_payout_method" => Ok(Self::UpdatePayoutMethod),
            "use_another_payout_method" => Ok(Self::UseAnotherPayoutMethod),
            "complete_verification" => Ok(Self::CompleteVerification),
            "withdraw_again" => Ok(Self::WithdrawAgain),
            "contact_bank" => Ok(Self::ContactBank),
            "contact_support" => Ok(Self::ContactSupport),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PostPayoutReversedPayloadDataFailureNextStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UpdatePayoutMethod => write!(f, "update_payout_method"),
            Self::UseAnotherPayoutMethod => write!(f, "use_another_payout_method"),
            Self::CompleteVerification => write!(f, "complete_verification"),
            Self::WithdrawAgain => write!(f, "withdraw_again"),
            Self::ContactBank => write!(f, "contact_bank"),
            Self::ContactSupport => write!(f, "contact_support"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
