pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct NotificationPreferenceState {
    /// What the user is now notified about in this scope, or `null` if the preference was cleared and the scope inherits its default again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<NotificationPreferenceStateLevel>,
    /// The scope that was written, resolved. `null` on a dimension means the preference is not narrowed there.
    #[serde(default)]
    pub scope: NotificationPreferenceScope,
    /// Which kind of preference was written: `experience_notification_preference` for an experience level, `notification_preference` for a topic override.
    pub r#type: NotificationPreferenceStateType,
}

impl NotificationPreferenceState {
    pub fn builder() -> NotificationPreferenceStateBuilder {
        <NotificationPreferenceStateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct NotificationPreferenceStateBuilder {
    level: Option<NotificationPreferenceStateLevel>,
    scope: Option<NotificationPreferenceScope>,
    r#type: Option<NotificationPreferenceStateType>,
}

impl NotificationPreferenceStateBuilder {
    pub fn level(mut self, value: NotificationPreferenceStateLevel) -> Self {
        self.level = Some(value);
        self
    }

    pub fn scope(mut self, value: NotificationPreferenceScope) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn r#type(mut self, value: NotificationPreferenceStateType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`NotificationPreferenceState`].
    /// This method will fail if any of the following fields are not set:
    /// - [`scope`](NotificationPreferenceStateBuilder::scope)
    /// - [`r#type`](NotificationPreferenceStateBuilder::r#type)
    pub fn build(self) -> Result<NotificationPreferenceState, BuildError> {
        Ok(NotificationPreferenceState {
            level: self.level,
            scope: self
                .scope
                .ok_or_else(|| BuildError::missing_field("scope"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
