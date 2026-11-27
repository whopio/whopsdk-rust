pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AdContentReviewTag {
    /// Whether this rule keeps the ad from running until it's fixed. `false` when the ad can still run and fixing it only lets the ad run on more networks.
    #[serde(default)]
    pub blocking: bool,
    #[serde(default)]
    pub locations: Vec<AdContentReviewTagLocationsItem>,
    /// The evidence the review recorded for this rule.
    #[serde(default)]
    pub message: String,
    /// The rule Whop content review found the ad breaks.
    #[serde(default)]
    pub title: String,
}

impl AdContentReviewTag {
    pub fn builder() -> AdContentReviewTagBuilder {
        <AdContentReviewTagBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdContentReviewTagBuilder {
    blocking: Option<bool>,
    locations: Option<Vec<AdContentReviewTagLocationsItem>>,
    message: Option<String>,
    title: Option<String>,
}

impl AdContentReviewTagBuilder {
    pub fn blocking(mut self, value: bool) -> Self {
        self.blocking = Some(value);
        self
    }

    pub fn locations(mut self, value: Vec<AdContentReviewTagLocationsItem>) -> Self {
        self.locations = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AdContentReviewTag`].
    /// This method will fail if any of the following fields are not set:
    /// - [`blocking`](AdContentReviewTagBuilder::blocking)
    /// - [`locations`](AdContentReviewTagBuilder::locations)
    /// - [`message`](AdContentReviewTagBuilder::message)
    /// - [`title`](AdContentReviewTagBuilder::title)
    pub fn build(self) -> Result<AdContentReviewTag, BuildError> {
        Ok(AdContentReviewTag {
            blocking: self
                .blocking
                .ok_or_else(|| BuildError::missing_field("blocking"))?,
            locations: self
                .locations
                .ok_or_else(|| BuildError::missing_field("locations"))?,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
        })
    }
}
