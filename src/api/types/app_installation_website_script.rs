pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AppInstallationWebsiteScript {
    /// Whether the app adds its script to every website of the account, including ones made later.
    #[serde(default)]
    pub all_websites: bool,
    #[serde(default)]
    pub website_ids: Vec<String>,
}

impl AppInstallationWebsiteScript {
    pub fn builder() -> AppInstallationWebsiteScriptBuilder {
        <AppInstallationWebsiteScriptBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AppInstallationWebsiteScriptBuilder {
    all_websites: Option<bool>,
    website_ids: Option<Vec<String>>,
}

impl AppInstallationWebsiteScriptBuilder {
    pub fn all_websites(mut self, value: bool) -> Self {
        self.all_websites = Some(value);
        self
    }

    pub fn website_ids(mut self, value: Vec<String>) -> Self {
        self.website_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AppInstallationWebsiteScript`].
    /// This method will fail if any of the following fields are not set:
    /// - [`all_websites`](AppInstallationWebsiteScriptBuilder::all_websites)
    /// - [`website_ids`](AppInstallationWebsiteScriptBuilder::website_ids)
    pub fn build(self) -> Result<AppInstallationWebsiteScript, BuildError> {
        Ok(AppInstallationWebsiteScript {
            all_websites: self
                .all_websites
                .ok_or_else(|| BuildError::missing_field("all_websites"))?,
            website_ids: self
                .website_ids
                .ok_or_else(|| BuildError::missing_field("website_ids"))?,
        })
    }
}
