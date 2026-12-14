pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateAppInstallationsRequest {
    /// The account's choice of website apps the app's script is allowed to load on. Only a signed-in team member of the account can change it, not the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_script: Option<UpdateAppInstallationsRequestAppScript>,
    /// Your app's own identifier for this installation, such as the ID of the linked account in another system, or `null` when none is set. At most 255 characters and unique across your app's installations, so you can find an installation with `GET /app_installations?external_id=`; setting one another installation already has returns a `409`. Only the app and its developer see it; for the account the app is installed on it is always `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Metadata keys to set, as string values. A key set to `null` is removed and keys you leave out don't change; an empty object clears every key. At most 50 keys; keys are at most 100 characters and values at most 500.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, Option<String>>>,
}

impl UpdateAppInstallationsRequest {
    pub fn builder() -> UpdateAppInstallationsRequestBuilder {
        <UpdateAppInstallationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAppInstallationsRequestBuilder {
    app_script: Option<UpdateAppInstallationsRequestAppScript>,
    external_id: Option<String>,
    metadata: Option<HashMap<String, Option<String>>>,
}

impl UpdateAppInstallationsRequestBuilder {
    pub fn app_script(mut self, value: UpdateAppInstallationsRequestAppScript) -> Self {
        self.app_script = Some(value);
        self
    }

    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }

    pub fn metadata(mut self, value: HashMap<String, Option<String>>) -> Self {
        self.metadata = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAppInstallationsRequest`].
    pub fn build(self) -> Result<UpdateAppInstallationsRequest, BuildError> {
        Ok(UpdateAppInstallationsRequest {
            app_script: self.app_script,
            external_id: self.external_id,
            metadata: self.metadata,
        })
    }
}
