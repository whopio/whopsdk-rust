pub use crate::prelude::*;

/// Always `experience_notification_preference`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ExperienceNotificationPreferenceType {
    #[serde(rename = "experience_notification_preference")]
    ExperienceNotificationPreference,
}
impl fmt::Display for ExperienceNotificationPreferenceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ExperienceNotificationPreference => "experience_notification_preference",
        };
        write!(f, "{}", s)
    }
}
