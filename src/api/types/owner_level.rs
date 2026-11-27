pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OwnerLevel {
    /// The level that applies: the highest the owner reached this month or in the 5 months before, from `0` up to `10`.
    #[serde(default)]
    pub current: i64,
    /// Points earned this month by the owner and their accounts, rounded down. An account whose month nets below zero counts as zero.
    #[serde(default)]
    pub points: i64,
    /// This month's points, split by where they were earned. Each source is net of its refunds, so one can be negative.
    #[serde(default)]
    pub points_by_source: OwnerLevelPoints,
    /// When this month's points reset to zero, as an ISO 8601 timestamp.
    #[serde(default)]
    pub resets_at: String,
}

impl OwnerLevel {
    pub fn builder() -> OwnerLevelBuilder {
        <OwnerLevelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OwnerLevelBuilder {
    current: Option<i64>,
    points: Option<i64>,
    points_by_source: Option<OwnerLevelPoints>,
    resets_at: Option<String>,
}

impl OwnerLevelBuilder {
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

    /// Consumes the builder and constructs a [`OwnerLevel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`current`](OwnerLevelBuilder::current)
    /// - [`points`](OwnerLevelBuilder::points)
    /// - [`points_by_source`](OwnerLevelBuilder::points_by_source)
    /// - [`resets_at`](OwnerLevelBuilder::resets_at)
    pub fn build(self) -> Result<OwnerLevel, BuildError> {
        Ok(OwnerLevel {
            current: self
                .current
                .ok_or_else(|| BuildError::missing_field("current"))?,
            points: self
                .points
                .ok_or_else(|| BuildError::missing_field("points"))?,
            points_by_source: self
                .points_by_source
                .ok_or_else(|| BuildError::missing_field("points_by_source"))?,
            resets_at: self
                .resets_at
                .ok_or_else(|| BuildError::missing_field("resets_at"))?,
        })
    }
}
