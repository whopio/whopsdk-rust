pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ExperienceNotificationPreference {
    /// What the user is notified about in the experience: `all` notifications, only `mentions`, or `nothing`.
    pub level: ExperienceNotificationPreferenceLevel,
    /// What the preference applies to. Echo it back to `PATCH /users/me/preferences/notifications` to change this preference.
    #[serde(default)]
    pub scope: NotificationPreferenceScope,
    /// Always `experience_notification_preference`.
    pub r#type: ExperienceNotificationPreferenceType,
}

impl ExperienceNotificationPreference {
    pub fn builder() -> ExperienceNotificationPreferenceBuilder {
        <ExperienceNotificationPreferenceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExperienceNotificationPreferenceBuilder {
    level: Option<ExperienceNotificationPreferenceLevel>,
    scope: Option<NotificationPreferenceScope>,
    r#type: Option<ExperienceNotificationPreferenceType>,
}

impl ExperienceNotificationPreferenceBuilder {
    pub fn level(mut self, value: ExperienceNotificationPreferenceLevel) -> Self {
        self.level = Some(value);
        self
    }

    pub fn scope(mut self, value: NotificationPreferenceScope) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn r#type(mut self, value: ExperienceNotificationPreferenceType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ExperienceNotificationPreference`].
    /// This method will fail if any of the following fields are not set:
    /// - [`level`](ExperienceNotificationPreferenceBuilder::level)
    /// - [`scope`](ExperienceNotificationPreferenceBuilder::scope)
    /// - [`r#type`](ExperienceNotificationPreferenceBuilder::r#type)
    pub fn build(self) -> Result<ExperienceNotificationPreference, BuildError> {
        Ok(ExperienceNotificationPreference {
            level: self
                .level
                .ok_or_else(|| BuildError::missing_field("level"))?,
            scope: self
                .scope
                .ok_or_else(|| BuildError::missing_field("scope"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
