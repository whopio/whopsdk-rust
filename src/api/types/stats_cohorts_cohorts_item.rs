pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct StatsCohortsCohortsItem {
    /// UTC date that the cohort starts, as `YYYY-MM-DD`.
    #[serde(default)]
    pub cohort: String,
    /// One point for each age that the cohort has reached, by column key. A metric with no rows for the cohort is `null`. In a cohort it has rows for, an age with no rows is `0`.
    #[serde(default)]
    pub points: Vec<StatsCohortsCohortsItemPointsItem>,
}

impl StatsCohortsCohortsItem {
    pub fn builder() -> StatsCohortsCohortsItemBuilder {
        <StatsCohortsCohortsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StatsCohortsCohortsItemBuilder {
    cohort: Option<String>,
    points: Option<Vec<StatsCohortsCohortsItemPointsItem>>,
}

impl StatsCohortsCohortsItemBuilder {
    pub fn cohort(mut self, value: impl Into<String>) -> Self {
        self.cohort = Some(value.into());
        self
    }

    pub fn points(mut self, value: Vec<StatsCohortsCohortsItemPointsItem>) -> Self {
        self.points = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StatsCohortsCohortsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cohort`](StatsCohortsCohortsItemBuilder::cohort)
    /// - [`points`](StatsCohortsCohortsItemBuilder::points)
    pub fn build(self) -> Result<StatsCohortsCohortsItem, BuildError> {
        Ok(StatsCohortsCohortsItem {
            cohort: self
                .cohort
                .ok_or_else(|| BuildError::missing_field("cohort"))?,
            points: self
                .points
                .ok_or_else(|| BuildError::missing_field("points"))?,
        })
    }
}
