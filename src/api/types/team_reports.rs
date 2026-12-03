pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TeamReports {
    /// How many team members report directly, with no manager in between.
    #[serde(default)]
    pub direct_count: i64,
    /// How many team members report at every level, directly or through a manager in between.
    #[serde(default)]
    pub total_count: i64,
}

impl TeamReports {
    pub fn builder() -> TeamReportsBuilder {
        <TeamReportsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TeamReportsBuilder {
    direct_count: Option<i64>,
    total_count: Option<i64>,
}

impl TeamReportsBuilder {
    pub fn direct_count(mut self, value: i64) -> Self {
        self.direct_count = Some(value);
        self
    }

    pub fn total_count(mut self, value: i64) -> Self {
        self.total_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TeamReports`].
    /// This method will fail if any of the following fields are not set:
    /// - [`direct_count`](TeamReportsBuilder::direct_count)
    /// - [`total_count`](TeamReportsBuilder::total_count)
    pub fn build(self) -> Result<TeamReports, BuildError> {
        Ok(TeamReports {
            direct_count: self
                .direct_count
                .ok_or_else(|| BuildError::missing_field("direct_count"))?,
            total_count: self
                .total_count
                .ok_or_else(|| BuildError::missing_field("total_count"))?,
        })
    }
}
