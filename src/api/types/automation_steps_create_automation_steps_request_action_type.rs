pub use crate::prelude::*;

/// What the step does: `wait` holds the member for `config.delay_seconds`, `email` emails them, and `message` sends them a message from a team member. `handwritten_card` mails them a handwritten card from the account owner for $3, paid with the account's `handwritten_cards_payment_method` preference. `logic_branch` sends them down one of `config.branches`. A draft step can switch between `email`, `message` and `handwritten_card`, which clears `config`. A `wait` or a `logic_branch` can't become another kind of step, or the other way round.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateAutomationStepsRequestActionType {
    Wait,
    Email,
    Message,
    HandwrittenCard,
    LogicBranch,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateAutomationStepsRequestActionType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Wait => serializer.serialize_str("wait"),
            Self::Email => serializer.serialize_str("email"),
            Self::Message => serializer.serialize_str("message"),
            Self::HandwrittenCard => serializer.serialize_str("handwritten_card"),
            Self::LogicBranch => serializer.serialize_str("logic_branch"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateAutomationStepsRequestActionType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "wait" => Ok(Self::Wait),
            "email" => Ok(Self::Email),
            "message" => Ok(Self::Message),
            "handwritten_card" => Ok(Self::HandwrittenCard),
            "logic_branch" => Ok(Self::LogicBranch),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateAutomationStepsRequestActionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wait => write!(f, "wait"),
            Self::Email => write!(f, "email"),
            Self::Message => write!(f, "message"),
            Self::HandwrittenCard => write!(f, "handwritten_card"),
            Self::LogicBranch => write!(f, "logic_branch"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
