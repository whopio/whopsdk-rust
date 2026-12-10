pub use crate::prelude::*;

/// The person who did the act, and what you know about them.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EventInputActor {
    /// The client's ID for the person, such as the visitor ID of the Whop Pixel. Set it before sign-in and keep it after sign-in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anonymous_id: Option<String>,
    /// The person's email address, as given. Send it also when it is only probable. Never send the email address of another person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The person's first name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// The gender that the person gave.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<EventInputActorGender>,
    /// The person's Whop user ID, prefixed `user_`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Other IDs of the person, keyed by kind, such as `fbp`, `fbc`, `gclid`, `ttclid` or `external_id`. `external_id` is your own ID for the person. Each key has up to 64 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifiers: Option<HashMap<String, String>>,
    /// The person's last name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// The person's phone number, as given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// The client's ID for the session. Start a new session after 30 minutes with no event, and after 24 hours.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

impl EventInputActor {
    pub fn builder() -> EventInputActorBuilder {
        <EventInputActorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventInputActorBuilder {
    anonymous_id: Option<String>,
    email: Option<String>,
    first_name: Option<String>,
    gender: Option<EventInputActorGender>,
    id: Option<String>,
    identifiers: Option<HashMap<String, String>>,
    last_name: Option<String>,
    phone: Option<String>,
    session_id: Option<String>,
}

impl EventInputActorBuilder {
    pub fn anonymous_id(mut self, value: impl Into<String>) -> Self {
        self.anonymous_id = Some(value.into());
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    pub fn gender(mut self, value: EventInputActorGender) -> Self {
        self.gender = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn identifiers(mut self, value: HashMap<String, String>) -> Self {
        self.identifiers = Some(value);
        self
    }

    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    pub fn session_id(mut self, value: impl Into<String>) -> Self {
        self.session_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EventInputActor`].
    pub fn build(self) -> Result<EventInputActor, BuildError> {
        Ok(EventInputActor {
            anonymous_id: self.anonymous_id,
            email: self.email,
            first_name: self.first_name,
            gender: self.gender,
            id: self.id,
            identifiers: self.identifiers,
            last_name: self.last_name,
            phone: self.phone,
            session_id: self.session_id,
        })
    }
}
