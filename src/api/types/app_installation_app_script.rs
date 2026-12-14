pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AppInstallationAppScript {
    #[serde(default)]
    pub allowed_app_ids: Vec<String>,
}

impl AppInstallationAppScript {
    pub fn builder() -> AppInstallationAppScriptBuilder {
        <AppInstallationAppScriptBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AppInstallationAppScriptBuilder {
    allowed_app_ids: Option<Vec<String>>,
}

impl AppInstallationAppScriptBuilder {
    pub fn allowed_app_ids(mut self, value: Vec<String>) -> Self {
        self.allowed_app_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AppInstallationAppScript`].
    /// This method will fail if any of the following fields are not set:
    /// - [`allowed_app_ids`](AppInstallationAppScriptBuilder::allowed_app_ids)
    pub fn build(self) -> Result<AppInstallationAppScript, BuildError> {
        Ok(AppInstallationAppScript {
            allowed_app_ids: self
                .allowed_app_ids
                .ok_or_else(|| BuildError::missing_field("allowed_app_ids"))?,
        })
    }
}
