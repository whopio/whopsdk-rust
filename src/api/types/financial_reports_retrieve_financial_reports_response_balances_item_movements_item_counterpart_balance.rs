pub use crate::prelude::*;

/// Other balance in a move between balances. `null` for all other movements.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RetrieveFinancialReportsResponseBalancesItemMovementsItemCounterpartBalance {
    Main,
    Treasury,
    Savings,
    CardCollateral,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for RetrieveFinancialReportsResponseBalancesItemMovementsItemCounterpartBalance {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Main => serializer.serialize_str("main"),
            Self::Treasury => serializer.serialize_str("treasury"),
            Self::Savings => serializer.serialize_str("savings"),
            Self::CardCollateral => serializer.serialize_str("card_collateral"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de>
    for RetrieveFinancialReportsResponseBalancesItemMovementsItemCounterpartBalance
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "main" => Ok(Self::Main),
            "treasury" => Ok(Self::Treasury),
            "savings" => Ok(Self::Savings),
            "card_collateral" => Ok(Self::CardCollateral),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for RetrieveFinancialReportsResponseBalancesItemMovementsItemCounterpartBalance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Main => write!(f, "main"),
            Self::Treasury => write!(f, "treasury"),
            Self::Savings => write!(f, "savings"),
            Self::CardCollateral => write!(f, "card_collateral"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
