pub use crate::prelude::*;

/// The account's choice of websites the app adds its script to. Only a signed-in team member of the account can change it, not the app.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateAppInstallationsRequestWebsiteScript {
    /// Add the app's script to every website of the account, including ones made later.
    #[serde(default)]
    pub all_websites: bool,
    /// When `all_websites` is `false`, the websites to add the script to, prefixed `app_`. An empty list removes it from all of them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website_ids: Option<Vec<String>>,
}

impl UpdateAppInstallationsRequestWebsiteScript {
    pub fn builder() -> UpdateAppInstallationsRequestWebsiteScriptBuilder {
        <UpdateAppInstallationsRequestWebsiteScriptBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAppInstallationsRequestWebsiteScriptBuilder {
    all_websites: Option<bool>,
    website_ids: Option<Vec<String>>,
}

impl UpdateAppInstallationsRequestWebsiteScriptBuilder {
    pub fn all_websites(mut self, value: bool) -> Self {
        self.all_websites = Some(value);
        self
    }

    pub fn website_ids(mut self, value: Vec<String>) -> Self {
        self.website_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAppInstallationsRequestWebsiteScript`].
    /// This method will fail if any of the following fields are not set:
    /// - [`all_websites`](UpdateAppInstallationsRequestWebsiteScriptBuilder::all_websites)
    pub fn build(self) -> Result<UpdateAppInstallationsRequestWebsiteScript, BuildError> {
        Ok(UpdateAppInstallationsRequestWebsiteScript {
            all_websites: self
                .all_websites
                .ok_or_else(|| BuildError::missing_field("all_websites"))?,
            website_ids: self.website_ids,
        })
    }
}
