pub use crate::prelude::*;

/// Randomization unit, and the only identity the assignment is keyed on. Evaluation fails rather than falling back to another identity. `user` (default) uses `subject[user_id]`. `account` uses `subject[account_id]`, so every user of an account gets the same arm. `anonymous` uses the anonymous id and survives sign-in. `member` uses `subject[member_id]`, the member of the account the subject is, with or without a user. Fixed after creation.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateExperimentsRequestBucketBy {
    User,
    Account,
    Anonymous,
    Member,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateExperimentsRequestBucketBy {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::User => serializer.serialize_str("user"),
            Self::Account => serializer.serialize_str("account"),
            Self::Anonymous => serializer.serialize_str("anonymous"),
            Self::Member => serializer.serialize_str("member"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateExperimentsRequestBucketBy {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "user" => Ok(Self::User),
            "account" => Ok(Self::Account),
            "anonymous" => Ok(Self::Anonymous),
            "member" => Ok(Self::Member),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateExperimentsRequestBucketBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::User => write!(f, "user"),
            Self::Account => write!(f, "account"),
            Self::Anonymous => write!(f, "anonymous"),
            Self::Member => write!(f, "member"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
