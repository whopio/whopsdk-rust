pub use crate::prelude::*;

/// A stat with its unit and its arms. `control` is always present. One more key per variant, named as the experiment's variants are, each with its lift over the control. A stat read against the period before the change has the one arm `after`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ExperimentReading {
    /// The control arm, the one arm every reading has: a test's control, or the period before a change.
    #[serde(default)]
    pub control: ExperimentArmResults,
    /// Which way the measure is expected to move.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<ExperimentReadingDirection>,
    /// The value the measure is expected to reach, in its own unit. `null` when there is no estimate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimate: Option<f64>,
    /// The stats metric, the key of `GET /stats/time_series/{metric}`.
    #[serde(default)]
    pub metric: String,
    /// The parameters of that metric beyond the account, as the stats API takes them.
    #[serde(default)]
    pub params: HashMap<String, String>,
    /// The unit of every arm's `value`, as the stats API names the metric's unit.
    #[serde(default)]
    pub unit: String,
}

impl ExperimentReading {
    pub fn builder() -> ExperimentReadingBuilder {
        <ExperimentReadingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExperimentReadingBuilder {
    control: Option<ExperimentArmResults>,
    direction: Option<ExperimentReadingDirection>,
    estimate: Option<f64>,
    metric: Option<String>,
    params: Option<HashMap<String, String>>,
    unit: Option<String>,
}

impl ExperimentReadingBuilder {
    pub fn control(mut self, value: ExperimentArmResults) -> Self {
        self.control = Some(value);
        self
    }

    pub fn direction(mut self, value: ExperimentReadingDirection) -> Self {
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

    pub fn unit(mut self, value: impl Into<String>) -> Self {
        self.unit = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ExperimentReading`].
    /// This method will fail if any of the following fields are not set:
    /// - [`control`](ExperimentReadingBuilder::control)
    /// - [`metric`](ExperimentReadingBuilder::metric)
    /// - [`params`](ExperimentReadingBuilder::params)
    /// - [`unit`](ExperimentReadingBuilder::unit)
    pub fn build(self) -> Result<ExperimentReading, BuildError> {
        Ok(ExperimentReading {
            control: self
                .control
                .ok_or_else(|| BuildError::missing_field("control"))?,
            direction: self.direction,
            estimate: self.estimate,
            metric: self
                .metric
                .ok_or_else(|| BuildError::missing_field("metric"))?,
            params: self
                .params
                .ok_or_else(|| BuildError::missing_field("params"))?,
            unit: self.unit.ok_or_else(|| BuildError::missing_field("unit"))?,
        })
    }
}
