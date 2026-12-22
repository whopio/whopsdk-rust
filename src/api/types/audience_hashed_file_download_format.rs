pub use crate::prelude::*;

/// Column layout of the hashed CSV (`sha256_customer_list`: `email,phone,fn,ln,ct,st,zip,country`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AudienceHashedFileDownloadFormat {
    #[serde(rename = "sha256_customer_list")]
    Sha256CustomerList,
}
impl fmt::Display for AudienceHashedFileDownloadFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Sha256CustomerList => "sha256_customer_list",
        };
        write!(f, "{}", s)
    }
}
