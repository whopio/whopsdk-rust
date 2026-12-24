pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ExperimentExposureBatchErrorsValue {
    #[serde(default)]
    pub message: String,
}

impl ExperimentExposureBatchErrorsValue {
    pub fn builder() -> ExperimentExposureBatchErrorsValueBuilder {
        <ExperimentExposureBatchErrorsValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExperimentExposureBatchErrorsValueBuilder {
    message: Option<String>,
}

impl ExperimentExposureBatchErrorsValueBuilder {
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ExperimentExposureBatchErrorsValue`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](ExperimentExposureBatchErrorsValueBuilder::message)
    pub fn build(self) -> Result<ExperimentExposureBatchErrorsValue, BuildError> {
        Ok(ExperimentExposureBatchErrorsValue {
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
