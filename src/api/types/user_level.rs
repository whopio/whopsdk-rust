pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserLevel {
    /// The level that applies: the highest the user reached this month or in the 5 months before, from `0` up to `10`. Public.
    #[serde(default)]
    pub current: i64,
    /// Points earned this month by the user and their accounts, rounded down. An account whose month nets below zero counts as zero. `null` unless you retrieve yourself with the reserved id `me` and have balance-read scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<i64>,
    /// This month's points, split by where they were earned. Each source is net of its refunds, so one can be negative. `null` unless you retrieve yourself with the reserved id `me` and have balance-read scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points_by_source: Option<OwnerLevelPoints>,
    /// When this month's points reset to zero, as an ISO 8601 timestamp. `null` unless you retrieve yourself with the reserved id `me` and have balance-read scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resets_at: Option<String>,
}

impl UserLevel {
    pub fn builder() -> UserLevelBuilder {
        <UserLevelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserLevelBuilder {
    current: Option<i64>,
    points: Option<i64>,
    points_by_source: Option<OwnerLevelPoints>,
    resets_at: Option<String>,
}

impl UserLevelBuilder {
    pub fn current(mut self, value: i64) -> Self {
        self.current = Some(value);
        self
    }

    pub fn points(mut self, value: i64) -> Self {
        self.points = Some(value);
        self
    }

    pub fn points_by_source(mut self, value: OwnerLevelPoints) -> Self {
        self.points_by_source = Some(value);
        self
    }

    pub fn resets_at(mut self, value: impl Into<String>) -> Self {
        self.resets_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UserLevel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`current`](UserLevelBuilder::current)
    pub fn build(self) -> Result<UserLevel, BuildError> {
        Ok(UserLevel {
            current: self
                .current
                .ok_or_else(|| BuildError::missing_field("current"))?,
            points: self.points,
            points_by_source: self.points_by_source,
            resets_at: self.resets_at,
        })
    }
}
