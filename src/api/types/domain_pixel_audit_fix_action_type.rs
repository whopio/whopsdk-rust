pub use crate::prelude::*;

/// The change. `pause_ad_group`: pause the ad group in `ids`. `set_daily_budget`: set the daily budget of the campaign or ad group in `ids` to `budget`. `relaunch_with_conversion_event`: a launched ad group can't change its event. Duplicate each campaign in `ids`, then set `new_conversion_event` on each copied ad group that optimizes for `old_conversion_event`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DomainPixelAuditFixActionType {
    PauseAdGroup,
    SetDailyBudget,
    RelaunchWithConversionEvent,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for DomainPixelAuditFixActionType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::PauseAdGroup => serializer.serialize_str("pause_ad_group"),
            Self::SetDailyBudget => serializer.serialize_str("set_daily_budget"),
            Self::RelaunchWithConversionEvent => {
                serializer.serialize_str("relaunch_with_conversion_event")
            }
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for DomainPixelAuditFixActionType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "pause_ad_group" => Ok(Self::PauseAdGroup),
            "set_daily_budget" => Ok(Self::SetDailyBudget),
            "relaunch_with_conversion_event" => Ok(Self::RelaunchWithConversionEvent),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for DomainPixelAuditFixActionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PauseAdGroup => write!(f, "pause_ad_group"),
            Self::SetDailyBudget => write!(f, "set_daily_budget"),
            Self::RelaunchWithConversionEvent => write!(f, "relaunch_with_conversion_event"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
