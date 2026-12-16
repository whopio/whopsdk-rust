pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ExperimentArmResults {
    /// The lower and upper bound of the confidence interval around `value`, in the same unit. `null` when unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence_interval: Option<Vec<f64>>,
    /// The lower and upper bound of the confidence interval around `lift_percentage`, in percentage points. `null` when unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lift_confidence_interval: Option<Vec<f64>>,
    /// This arm's change over the control, as a percentage of the control. `null` on the control, or when the control's value is zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lift_percentage: Option<f64>,
    /// This arm's change over the control, in the reading's unit. `null` on the control.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lift_unit: Option<f64>,
    /// This arm's own parameters where they differ from the reading's. `null` when they do not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<HashMap<String, Option<String>>>,
    /// How many entered the measure on this arm, such as the visitors shown this version for a funnel. `null` when the measure has no such count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_size: Option<i64>,
    /// Whether the change is statistically significant. If the control has no conversions, this tests the absolute change in conversion rate. Otherwise, `lift_confidence_interval` must exclude zero. `false` for insufficient data. `null` on the control.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statistically_significant: Option<bool>,
    /// The measure on this arm, in the reading's unit. `null` when unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub value: Option<f64>,
}

impl ExperimentArmResults {
    pub fn builder() -> ExperimentArmResultsBuilder {
        <ExperimentArmResultsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExperimentArmResultsBuilder {
    confidence_interval: Option<Vec<f64>>,
    lift_confidence_interval: Option<Vec<f64>>,
    lift_percentage: Option<f64>,
    lift_unit: Option<f64>,
    params: Option<HashMap<String, Option<String>>>,
    sample_size: Option<i64>,
    statistically_significant: Option<bool>,
    value: Option<f64>,
}

impl ExperimentArmResultsBuilder {
    pub fn confidence_interval(mut self, value: Vec<f64>) -> Self {
        self.confidence_interval = Some(value);
        self
    }

    pub fn lift_confidence_interval(mut self, value: Vec<f64>) -> Self {
        self.lift_confidence_interval = Some(value);
        self
    }

    pub fn lift_percentage(mut self, value: f64) -> Self {
        self.lift_percentage = Some(value);
        self
    }

    pub fn lift_unit(mut self, value: f64) -> Self {
        self.lift_unit = Some(value);
        self
    }

    pub fn params(mut self, value: HashMap<String, Option<String>>) -> Self {
        self.params = Some(value);
        self
    }

    pub fn sample_size(mut self, value: i64) -> Self {
        self.sample_size = Some(value);
        self
    }

    pub fn statistically_significant(mut self, value: bool) -> Self {
        self.statistically_significant = Some(value);
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ExperimentArmResults`].
    pub fn build(self) -> Result<ExperimentArmResults, BuildError> {
        Ok(ExperimentArmResults {
            confidence_interval: self.confidence_interval,
            lift_confidence_interval: self.lift_confidence_interval,
            lift_percentage: self.lift_percentage,
            lift_unit: self.lift_unit,
            params: self.params,
            sample_size: self.sample_size,
            statistically_significant: self.statistically_significant,
            value: self.value,
        })
    }
}
