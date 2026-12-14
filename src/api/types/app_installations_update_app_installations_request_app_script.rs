pub use crate::prelude::*;

/// The account's choice of website apps the app's script is allowed to load on. Only a signed-in team member of the account can change it, not the app.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateAppInstallationsRequestAppScript {
    /// The account's website apps the app's script is allowed to load on, prefixed `app_`. These are website apps, not the installed app. Empty when none.
    #[serde(default)]
    pub allowed_app_ids: Vec<String>,
}

impl UpdateAppInstallationsRequestAppScript {
    pub fn builder() -> UpdateAppInstallationsRequestAppScriptBuilder {
        <UpdateAppInstallationsRequestAppScriptBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAppInstallationsRequestAppScriptBuilder {
    allowed_app_ids: Option<Vec<String>>,
}

impl UpdateAppInstallationsRequestAppScriptBuilder {
    pub fn allowed_app_ids(mut self, value: Vec<String>) -> Self {
        self.allowed_app_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAppInstallationsRequestAppScript`].
    /// This method will fail if any of the following fields are not set:
    /// - [`allowed_app_ids`](UpdateAppInstallationsRequestAppScriptBuilder::allowed_app_ids)
    pub fn build(self) -> Result<UpdateAppInstallationsRequestAppScript, BuildError> {
        Ok(UpdateAppInstallationsRequestAppScript {
            allowed_app_ids: self
                .allowed_app_ids
                .ok_or_else(|| BuildError::missing_field("allowed_app_ids"))?,
        })
    }
}
