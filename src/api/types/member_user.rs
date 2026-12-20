pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MemberUser {
    #[serde(default)]
    pub badges: Vec<UserBadge>,
    /// The user's city, derived from their IP address. `null` when unknown or the user turned off location sharing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// The user's country as an ISO 3166-1 alpha-2 code, like `US`, derived from their IP address. `null` when unknown or the user turned off location sharing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// User ID, prefixed `user_`.
    #[serde(default)]
    pub id: String,
    /// The user's saved Whop language code, such as `es`. `null` when unset. Omitted in webhooks and without `member:basic:read` on the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// Display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Avatar wrapper. Its `url` is always present, and is a generated placeholder when the user set no picture.
    #[serde(default)]
    pub profile_picture: UserProfilePicture,
    /// The user's state or region code, like `CA`, derived from their IP address. `null` when unknown or the user turned off location sharing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// The user's IP-based IANA time zone, such as `America/Costa_Rica`. `null` when unknown or the user hides their location. Omitted in webhooks and without `member:basic:read` on the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// Public username.
    #[serde(default)]
    pub username: String,
}

impl MemberUser {
    pub fn builder() -> MemberUserBuilder {
        <MemberUserBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MemberUserBuilder {
    badges: Option<Vec<UserBadge>>,
    city: Option<String>,
    country: Option<String>,
    id: Option<String>,
    locale: Option<String>,
    name: Option<String>,
    profile_picture: Option<UserProfilePicture>,
    state: Option<String>,
    time_zone: Option<String>,
    username: Option<String>,
}

impl MemberUserBuilder {
    pub fn badges(mut self, value: Vec<UserBadge>) -> Self {
        self.badges = Some(value);
        self
    }

    pub fn city(mut self, value: impl Into<String>) -> Self {
        self.city = Some(value.into());
        self
    }

    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn locale(mut self, value: impl Into<String>) -> Self {
        self.locale = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn profile_picture(mut self, value: UserProfilePicture) -> Self {
        self.profile_picture = Some(value);
        self
    }

    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    pub fn time_zone(mut self, value: impl Into<String>) -> Self {
        self.time_zone = Some(value.into());
        self
    }

    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MemberUser`].
    /// This method will fail if any of the following fields are not set:
    /// - [`badges`](MemberUserBuilder::badges)
    /// - [`id`](MemberUserBuilder::id)
    /// - [`profile_picture`](MemberUserBuilder::profile_picture)
    /// - [`username`](MemberUserBuilder::username)
    pub fn build(self) -> Result<MemberUser, BuildError> {
        Ok(MemberUser {
            badges: self
                .badges
                .ok_or_else(|| BuildError::missing_field("badges"))?,
            city: self.city,
            country: self.country,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            locale: self.locale,
            name: self.name,
            profile_picture: self
                .profile_picture
                .ok_or_else(|| BuildError::missing_field("profile_picture"))?,
            state: self.state,
            time_zone: self.time_zone,
            username: self
                .username
                .ok_or_else(|| BuildError::missing_field("username"))?,
        })
    }
}
