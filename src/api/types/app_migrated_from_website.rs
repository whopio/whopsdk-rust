pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AppMigratedFromWebsite {
    /// Milliseconds this website's draft took to send its home page from Whop's servers, timed alongside `source_load_ms`. `null` while `building` or when it could not be timed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub load_ms: Option<i64>,
    /// Milliseconds the owner's own website took to send its home page from Whop's servers, the middle of five timings taken after two warm-up loads. `null` while `building` or when it could not be timed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_load_ms: Option<i64>,
    /// The address of the owner's own website that Whop rebuilt this website from, such as `https://shop.example.com`.
    #[serde(default)]
    pub source_url: String,
    /// `building` while Whop is still rebuilding the site, `ready` once the rebuilt site is drafted and waiting for the owner to publish it.
    pub status: AppMigratedFromWebsiteStatus,
}

impl AppMigratedFromWebsite {
    pub fn builder() -> AppMigratedFromWebsiteBuilder {
        <AppMigratedFromWebsiteBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AppMigratedFromWebsiteBuilder {
    load_ms: Option<i64>,
    source_load_ms: Option<i64>,
    source_url: Option<String>,
    status: Option<AppMigratedFromWebsiteStatus>,
}

impl AppMigratedFromWebsiteBuilder {
    pub fn load_ms(mut self, value: i64) -> Self {
        self.load_ms = Some(value);
        self
    }

    pub fn source_load_ms(mut self, value: i64) -> Self {
        self.source_load_ms = Some(value);
        self
    }

    pub fn source_url(mut self, value: impl Into<String>) -> Self {
        self.source_url = Some(value.into());
        self
    }

    pub fn status(mut self, value: AppMigratedFromWebsiteStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AppMigratedFromWebsite`].
    /// This method will fail if any of the following fields are not set:
    /// - [`source_url`](AppMigratedFromWebsiteBuilder::source_url)
    /// - [`status`](AppMigratedFromWebsiteBuilder::status)
    pub fn build(self) -> Result<AppMigratedFromWebsite, BuildError> {
        Ok(AppMigratedFromWebsite {
            load_ms: self.load_ms,
            source_load_ms: self.source_load_ms,
            source_url: self
                .source_url
                .ok_or_else(|| BuildError::missing_field("source_url"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
