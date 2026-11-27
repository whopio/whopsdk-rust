pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RecommendedActionStat {
    /// Which way the measure should move.
    pub direction: RecommendedActionStatDirection,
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
    pub params: HashMap<String, serde_json::Value>,
}

impl RecommendedActionStat {
    pub fn builder() -> RecommendedActionStatBuilder {
        <RecommendedActionStatBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionStatBuilder {
    direction: Option<RecommendedActionStatDirection>,
    estimate: Option<f64>,
    metric: Option<String>,
    params: Option<HashMap<String, serde_json::Value>>,
}

impl RecommendedActionStatBuilder {
    pub fn direction(mut self, value: RecommendedActionStatDirection) -> Self {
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

    pub fn params(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.params = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionStat`].
    /// This method will fail if any of the following fields are not set:
    /// - [`direction`](RecommendedActionStatBuilder::direction)
    /// - [`metric`](RecommendedActionStatBuilder::metric)
    /// - [`params`](RecommendedActionStatBuilder::params)
    pub fn build(self) -> Result<RecommendedActionStat, BuildError> {
        Ok(RecommendedActionStat {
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
