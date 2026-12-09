pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ListDomainsRequestAuditType {
    #[serde(rename = "pixel")]
    Pixel,
}
impl fmt::Display for ListDomainsRequestAuditType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Pixel => "pixel",
        };
        write!(f, "{}", s)
    }
}
