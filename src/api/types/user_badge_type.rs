pub use crate::prelude::*;

/// Badge category. `whop_team` identifies a Whop team member. `verified_partner` identifies a verified member of the Whop Partners program.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UserBadgeType {
    WhopTeam,
    VerifiedPartner,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UserBadgeType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::WhopTeam => serializer.serialize_str("whop_team"),
            Self::VerifiedPartner => serializer.serialize_str("verified_partner"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UserBadgeType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "whop_team" => Ok(Self::WhopTeam),
            "verified_partner" => Ok(Self::VerifiedPartner),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UserBadgeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WhopTeam => write!(f, "whop_team"),
            Self::VerifiedPartner => write!(f, "verified_partner"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
