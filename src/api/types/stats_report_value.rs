pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum StatsReportValue {
    Money(Money),

    StatsPropertyValue(StatsPropertyValue),

    Double(f64),
}

impl StatsReportValue {
    pub fn is_money(&self) -> bool {
        matches!(self, Self::Money(_))
    }

    pub fn is_stats_property_value(&self) -> bool {
        matches!(self, Self::StatsPropertyValue(_))
    }

    pub fn is_double(&self) -> bool {
        matches!(self, Self::Double(_))
    }

    pub fn as_money(&self) -> Option<&Money> {
        match self {
            Self::Money(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_money(self) -> Option<Money> {
        match self {
            Self::Money(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_stats_property_value(&self) -> Option<&StatsPropertyValue> {
        match self {
            Self::StatsPropertyValue(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_stats_property_value(self) -> Option<StatsPropertyValue> {
        match self {
            Self::StatsPropertyValue(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_double(&self) -> Option<&f64> {
        match self {
            Self::Double(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_double(self) -> Option<f64> {
        match self {
            Self::Double(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for StatsReportValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Money(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::StatsPropertyValue(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::Double(value) => write!(f, "{}", value),
        }
    }
}
