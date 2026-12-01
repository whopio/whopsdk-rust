pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReviewUser {
    /// The unique identifier for the user.
    #[serde(default)]
    pub id: String,
    /// The user's display name shown on their public profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The user's avatar. Its `url` is always present. It is a generated placeholder when the user set no picture.
    #[serde(default)]
    pub profile_picture: UserProfilePicture,
    /// The user's unique username shown on their public profile.
    #[serde(default)]
    pub username: String,
}

impl ReviewUser {
    pub fn builder() -> ReviewUserBuilder {
        <ReviewUserBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReviewUserBuilder {
    id: Option<String>,
    name: Option<String>,
    profile_picture: Option<UserProfilePicture>,
    username: Option<String>,
}

impl ReviewUserBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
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

    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ReviewUser`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](ReviewUserBuilder::id)
    /// - [`profile_picture`](ReviewUserBuilder::profile_picture)
    /// - [`username`](ReviewUserBuilder::username)
    pub fn build(self) -> Result<ReviewUser, BuildError> {
        Ok(ReviewUser {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name,
            profile_picture: self
                .profile_picture
                .ok_or_else(|| BuildError::missing_field("profile_picture"))?,
            username: self
                .username
                .ok_or_else(|| BuildError::missing_field("username"))?,
        })
    }
}
