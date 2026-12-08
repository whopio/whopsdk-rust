pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ListEarningsResponseDataItemResourceIncomeSourceObject {
    #[serde(rename = "commission")]
    Commission,
}
impl fmt::Display for ListEarningsResponseDataItemResourceIncomeSourceObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Commission => "commission",
        };
        write!(f, "{}", s)
    }
}
