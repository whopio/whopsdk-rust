pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum CreateEventsResponse {
    CreateEventsResponseId(CreateEventsResponseId),

    CreateEventsResponseEvents(CreateEventsResponseEvents),
}

impl CreateEventsResponse {
    pub fn is_create_events_response_id(&self) -> bool {
        matches!(self, Self::CreateEventsResponseId(_))
    }

    pub fn is_create_events_response_events(&self) -> bool {
        matches!(self, Self::CreateEventsResponseEvents(_))
    }

    pub fn as_create_events_response_id(&self) -> Option<&CreateEventsResponseId> {
        match self {
            Self::CreateEventsResponseId(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_create_events_response_id(self) -> Option<CreateEventsResponseId> {
        match self {
            Self::CreateEventsResponseId(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_create_events_response_events(&self) -> Option<&CreateEventsResponseEvents> {
        match self {
            Self::CreateEventsResponseEvents(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_create_events_response_events(self) -> Option<CreateEventsResponseEvents> {
        match self {
            Self::CreateEventsResponseEvents(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for CreateEventsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreateEventsResponseId(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CreateEventsResponseEvents(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
