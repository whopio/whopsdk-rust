pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ExperimentStat {
    /// Which way the measure should move.
    pub direction: ExperimentStatDirection,
    /// The value the measure is expected to reach, in its own unit. `null` when there is no estimate.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub estimate: Option<f64>,
    /// The stats metric, the key of `GET /stats/time_series/{metric}`.
    #[serde(default)]
    pub metric: String,
    /// The parameters of that metric beyond the account, as the stats API takes them.
    #[serde(default)]
    pub params: HashMap<String, String>,
}

impl ExperimentStat {
    pub fn builder() -> ExperimentStatBuilder {
        <ExperimentStatBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExperimentStatBuilder {
    direction: Option<ExperimentStatDirection>,
    estimate: Option<f64>,
    metric: Option<String>,
    params: Option<HashMap<String, String>>,
}

impl ExperimentStatBuilder {
    pub fn direction(mut self, value: ExperimentStatDirection) -> Self {
        self.direction = Some(value);
        self
    }

    pub fn estimate(mut self, value: f64) -> Self {
        self.estimate = Some(value);
        self
    }

    pub fn metric(mut self, value: impl Into<String>) -> Self {
        self.metric = Some(value.into());
        self
    }

    pub fn params(mut self, value: HashMap<String, String>) -> Self {
        self.params = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ExperimentStat`].
    /// This method will fail if any of the following fields are not set:
    /// - [`direction`](ExperimentStatBuilder::direction)
    /// - [`metric`](ExperimentStatBuilder::metric)
    /// - [`params`](ExperimentStatBuilder::params)
    pub fn build(self) -> Result<ExperimentStat, BuildError> {
        Ok(ExperimentStat {
            direction: self
                .direction
                .ok_or_else(|| BuildError::missing_field("direction"))?,
            estimate: self.estimate,
            metric: self
                .metric
                .ok_or_else(|| BuildError::missing_field("metric"))?,
            params: self
                .params
                .ok_or_else(|| BuildError::missing_field("params"))?,
        })
    }
}
