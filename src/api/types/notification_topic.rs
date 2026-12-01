pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct NotificationTopic {
    /// Whether notifications for this topic are enabled by default when the user has not set a preference.
    #[serde(default)]
    pub default_preference_value: bool,
    /// Human-readable explanation of what notifications in this topic are about. `null` when no description has been set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether this topic's email is on by default when the user has not set an `email` preference. Usually equals `default_preference_value`; topics that would send an email per payment default off.
    #[serde(default)]
    pub email_default_value: bool,
    /// How the topic sends email. `optional` means a preference with channel `email` turns its emails on or off. `always` means its emails are sent whatever the preferences say. `unavailable` means the topic sends no email.
    pub email_delivery: NotificationTopicEmailDelivery,
    /// Whether a preference with no channel also turns this topic's email on or off. When `false`, only a preference with channel `email` changes its email.
    #[serde(default)]
    pub every_channel_covers_email: bool,
    /// Notification topic ID, prefixed `topic_`. This is the value the notification preference endpoints take as `topic_id`.
    #[serde(default)]
    pub id: String,
    /// Stable, human-readable name for the category, such as `new-follower`. Unlike `id`, it is the same in every environment, which makes it the value to match on in code and to read in logs. Treat it as an opaque string: the set is open and the casing is historical rather than normalized.
    #[serde(default)]
    pub identifier: String,
    /// Whether this topic exclusively handles mention-based notifications.
    #[serde(default)]
    pub is_mention: bool,
    /// Display name shown in notification preference settings.
    #[serde(default)]
    pub name: String,
    /// How the topic sends push and in-app notifications. `optional` means a preference with channel `mobile` or `in_app` turns them on or off. A `mobile` preference wins over an `in_app` one. `unavailable` means the topic sends no push or in-app notification.
    pub push_delivery: NotificationTopicPushDelivery,
    /// Scope of the topic: whether it applies to an account, a user, or an account's team.
    pub topic_type: NotificationTopicTopicType,
}

impl NotificationTopic {
    pub fn builder() -> NotificationTopicBuilder {
        <NotificationTopicBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct NotificationTopicBuilder {
    default_preference_value: Option<bool>,
    description: Option<String>,
    email_default_value: Option<bool>,
    email_delivery: Option<NotificationTopicEmailDelivery>,
    every_channel_covers_email: Option<bool>,
    id: Option<String>,
    identifier: Option<String>,
    is_mention: Option<bool>,
    name: Option<String>,
    push_delivery: Option<NotificationTopicPushDelivery>,
    topic_type: Option<NotificationTopicTopicType>,
}

impl NotificationTopicBuilder {
    pub fn default_preference_value(mut self, value: bool) -> Self {
        self.default_preference_value = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn email_default_value(mut self, value: bool) -> Self {
        self.email_default_value = Some(value);
        self
    }

    pub fn email_delivery(mut self, value: NotificationTopicEmailDelivery) -> Self {
        self.email_delivery = Some(value);
        self
    }

    pub fn every_channel_covers_email(mut self, value: bool) -> Self {
        self.every_channel_covers_email = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn identifier(mut self, value: impl Into<String>) -> Self {
        self.identifier = Some(value.into());
        self
    }

    pub fn is_mention(mut self, value: bool) -> Self {
        self.is_mention = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn push_delivery(mut self, value: NotificationTopicPushDelivery) -> Self {
        self.push_delivery = Some(value);
        self
    }

    pub fn topic_type(mut self, value: NotificationTopicTopicType) -> Self {
        self.topic_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`NotificationTopic`].
    /// This method will fail if any of the following fields are not set:
    /// - [`default_preference_value`](NotificationTopicBuilder::default_preference_value)
    /// - [`email_default_value`](NotificationTopicBuilder::email_default_value)
    /// - [`email_delivery`](NotificationTopicBuilder::email_delivery)
    /// - [`every_channel_covers_email`](NotificationTopicBuilder::every_channel_covers_email)
    /// - [`id`](NotificationTopicBuilder::id)
    /// - [`identifier`](NotificationTopicBuilder::identifier)
    /// - [`is_mention`](NotificationTopicBuilder::is_mention)
    /// - [`name`](NotificationTopicBuilder::name)
    /// - [`push_delivery`](NotificationTopicBuilder::push_delivery)
    /// - [`topic_type`](NotificationTopicBuilder::topic_type)
    pub fn build(self) -> Result<NotificationTopic, BuildError> {
        Ok(NotificationTopic {
            default_preference_value: self
                .default_preference_value
                .ok_or_else(|| BuildError::missing_field("default_preference_value"))?,
            description: self.description,
            email_default_value: self
                .email_default_value
                .ok_or_else(|| BuildError::missing_field("email_default_value"))?,
            email_delivery: self
                .email_delivery
                .ok_or_else(|| BuildError::missing_field("email_delivery"))?,
            every_channel_covers_email: self
                .every_channel_covers_email
                .ok_or_else(|| BuildError::missing_field("every_channel_covers_email"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            identifier: self
                .identifier
                .ok_or_else(|| BuildError::missing_field("identifier"))?,
            is_mention: self
                .is_mention
                .ok_or_else(|| BuildError::missing_field("is_mention"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            push_delivery: self
                .push_delivery
                .ok_or_else(|| BuildError::missing_field("push_delivery"))?,
            topic_type: self
                .topic_type
                .ok_or_else(|| BuildError::missing_field("topic_type"))?,
        })
    }
}
