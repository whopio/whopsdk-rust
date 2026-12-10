pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum CreateEventsRequestBody {
    EventInput(EventInput),

    CreateEventsRequestBodyEvents(CreateEventsRequestBodyEvents),
}

impl CreateEventsRequestBody {
    pub fn is_event_input(&self) -> bool {
        matches!(self, Self::EventInput(_))
    }

    pub fn is_create_events_request_body_events(&self) -> bool {
        matches!(self, Self::CreateEventsRequestBodyEvents(_))
    }

    pub fn as_event_input(&self) -> Option<&EventInput> {
        match self {
            Self::EventInput(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_event_input(self) -> Option<EventInput> {
        match self {
            Self::EventInput(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_create_events_request_body_events(&self) -> Option<&CreateEventsRequestBodyEvents> {
        match self {
            Self::CreateEventsRequestBodyEvents(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_create_events_request_body_events(self) -> Option<CreateEventsRequestBodyEvents> {
        match self {
            Self::CreateEventsRequestBodyEvents(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for CreateEventsRequestBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EventInput(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CreateEventsRequestBodyEvents(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
