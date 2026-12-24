pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ExperimentExposureBatch {
    /// Why a listed key was left out of `exposures`, by key: the error evaluating that key alone with `flag_key` returns. Present only when a key was left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<HashMap<String, ExperimentExposureBatchErrorsValue>>,
    #[serde(default)]
    pub exposures: HashMap<String, ExperimentExposure>,
}

impl ExperimentExposureBatch {
    pub fn builder() -> ExperimentExposureBatchBuilder {
        <ExperimentExposureBatchBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExperimentExposureBatchBuilder {
    errors: Option<HashMap<String, ExperimentExposureBatchErrorsValue>>,
    exposures: Option<HashMap<String, ExperimentExposure>>,
}

impl ExperimentExposureBatchBuilder {
    pub fn errors(mut self, value: HashMap<String, ExperimentExposureBatchErrorsValue>) -> Self {
        self.errors = Some(value);
        self
    }

    pub fn exposures(mut self, value: HashMap<String, ExperimentExposure>) -> Self {
        self.exposures = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ExperimentExposureBatch`].
    /// This method will fail if any of the following fields are not set:
    /// - [`exposures`](ExperimentExposureBatchBuilder::exposures)
    pub fn build(self) -> Result<ExperimentExposureBatch, BuildError> {
        Ok(ExperimentExposureBatch {
            errors: self.errors,
            exposures: self
                .exposures
                .ok_or_else(|| BuildError::missing_field("exposures"))?,
        })
    }
}
