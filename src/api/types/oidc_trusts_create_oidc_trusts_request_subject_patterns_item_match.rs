pub use crate::prelude::*;

/// How `value` is compared with the token's `sub`. `exact` requires the same string. `wildcard` lets `*` match any run of characters and `?` one character, and `\` escapes the next character.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateOidcTrustsRequestSubjectPatternsItemMatch {
    Exact,
    Wildcard,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateOidcTrustsRequestSubjectPatternsItemMatch {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Exact => serializer.serialize_str("exact"),
            Self::Wildcard => serializer.serialize_str("wildcard"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateOidcTrustsRequestSubjectPatternsItemMatch {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "exact" => Ok(Self::Exact),
            "wildcard" => Ok(Self::Wildcard),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateOidcTrustsRequestSubjectPatternsItemMatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exact => write!(f, "exact"),
            Self::Wildcard => write!(f, "wildcard"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
