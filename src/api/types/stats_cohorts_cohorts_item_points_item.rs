pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct StatsCohortsCohortsItemPointsItem {
    /// Whole intervals since the start of the cohort.
    #[serde(default)]
    pub age: i64,
    /// Whether the age has ended. The value of an age that has not ended can still grow.
    #[serde(default)]
    pub complete: bool,
    /// Start of the age, as an ISO 8601 timestamp in UTC.
    #[serde(default)]
    pub from: String,
    /// End of the age, as an ISO 8601 timestamp in UTC.
    #[serde(default)]
    pub to: String,
}

impl StatsCohortsCohortsItemPointsItem {
    pub fn builder() -> StatsCohortsCohortsItemPointsItemBuilder {
        <StatsCohortsCohortsItemPointsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StatsCohortsCohortsItemPointsItemBuilder {
    age: Option<i64>,
    complete: Option<bool>,
    from: Option<String>,
    to: Option<String>,
}

impl StatsCohortsCohortsItemPointsItemBuilder {
    pub fn age(mut self, value: i64) -> Self {
        self.age = Some(value);
        self
    }

    pub fn complete(mut self, value: bool) -> Self {
        self.complete = Some(value);
        self
    }

    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`StatsCohortsCohortsItemPointsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`age`](StatsCohortsCohortsItemPointsItemBuilder::age)
    /// - [`complete`](StatsCohortsCohortsItemPointsItemBuilder::complete)
    /// - [`from`](StatsCohortsCohortsItemPointsItemBuilder::from)
    /// - [`to`](StatsCohortsCohortsItemPointsItemBuilder::to)
    pub fn build(self) -> Result<StatsCohortsCohortsItemPointsItem, BuildError> {
        Ok(StatsCohortsCohortsItemPointsItem {
            age: self.age.ok_or_else(|| BuildError::missing_field("age"))?,
            complete: self
                .complete
                .ok_or_else(|| BuildError::missing_field("complete"))?,
            from: self.from.ok_or_else(|| BuildError::missing_field("from"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
        })
    }
}
