pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UserBadge {
    /// Badge category. `whop_team` identifies a Whop team member. `verified_partner` identifies a verified member of the Whop Partners program.
    pub r#type: UserBadgeType,
}

impl UserBadge {
    pub fn builder() -> UserBadgeBuilder {
        <UserBadgeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserBadgeBuilder {
    r#type: Option<UserBadgeType>,
}

impl UserBadgeBuilder {
    pub fn r#type(mut self, value: UserBadgeType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserBadge`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](UserBadgeBuilder::r#type)
    pub fn build(self) -> Result<UserBadge, BuildError> {
        Ok(UserBadge {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
