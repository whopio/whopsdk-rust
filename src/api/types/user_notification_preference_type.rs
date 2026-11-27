pub use crate::prelude::*;

/// Always `notification_preference`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum UserNotificationPreferenceType {
    #[serde(rename = "notification_preference")]
    NotificationPreference,
}
impl fmt::Display for UserNotificationPreferenceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::NotificationPreference => "notification_preference",
        };
        write!(f, "{}", s)
    }
}
