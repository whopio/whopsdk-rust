pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct StatsCohorts {
    /// Event that puts an owner in a cohort.
    #[serde(default)]
    pub anchor: String,
    /// One entry for each cohort that has data, oldest first.
    #[serde(default)]
    pub cohorts: Vec<StatsCohortsCohortsItem>,
    /// The path metric first, then any `additional_metrics` in order.
    #[serde(default)]
    pub columns: Vec<StatsColumn>,
    /// When the data was read, as an ISO 8601 timestamp.
    #[serde(default)]
    pub data_as_of: String,
    /// Length of each cohort and of each age.
    #[serde(default)]
    pub interval: String,
}

impl StatsCohorts {
    pub fn builder() -> StatsCohortsBuilder {
        <StatsCohortsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StatsCohortsBuilder {
    anchor: Option<String>,
    cohorts: Option<Vec<StatsCohortsCohortsItem>>,
    columns: Option<Vec<StatsColumn>>,
    data_as_of: Option<String>,
    interval: Option<String>,
}

impl StatsCohortsBuilder {
    pub fn anchor(mut self, value: impl Into<String>) -> Self {
        self.anchor = Some(value.into());
        self
    }

    pub fn cohorts(mut self, value: Vec<StatsCohortsCohortsItem>) -> Self {
        self.cohorts = Some(value);
        self
    }

    pub fn columns(mut self, value: Vec<StatsColumn>) -> Self {
        self.columns = Some(value);
        self
    }

    pub fn data_as_of(mut self, value: impl Into<String>) -> Self {
        self.data_as_of = Some(value.into());
        self
    }

    pub fn interval(mut self, value: impl Into<String>) -> Self {
        self.interval = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`StatsCohorts`].
    /// This method will fail if any of the following fields are not set:
    /// - [`anchor`](StatsCohortsBuilder::anchor)
    /// - [`cohorts`](StatsCohortsBuilder::cohorts)
    /// - [`columns`](StatsCohortsBuilder::columns)
    /// - [`data_as_of`](StatsCohortsBuilder::data_as_of)
    /// - [`interval`](StatsCohortsBuilder::interval)
    pub fn build(self) -> Result<StatsCohorts, BuildError> {
        Ok(StatsCohorts {
            anchor: self
                .anchor
                .ok_or_else(|| BuildError::missing_field("anchor"))?,
            cohorts: self
                .cohorts
                .ok_or_else(|| BuildError::missing_field("cohorts"))?,
            columns: self
                .columns
                .ok_or_else(|| BuildError::missing_field("columns"))?,
            data_as_of: self
                .data_as_of
                .ok_or_else(|| BuildError::missing_field("data_as_of"))?,
            interval: self
                .interval
                .ok_or_else(|| BuildError::missing_field("interval"))?,
        })
    }
}
