pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AdContentReview {
    /// Whether the ad is held back for a rule the review found on its website. Changing the website and rechecking it can clear the ad.
    #[serde(default)]
    pub blocked_by_website: bool,
    /// `reviewed` once Whop content review finishes, `in_review` while it runs, `not_reviewed` when it never ran.
    pub status: AdContentReviewStatus,
    #[serde(default)]
    pub tags: Vec<AdContentReviewTag>,
}

impl AdContentReview {
    pub fn builder() -> AdContentReviewBuilder {
        <AdContentReviewBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdContentReviewBuilder {
    blocked_by_website: Option<bool>,
    status: Option<AdContentReviewStatus>,
    tags: Option<Vec<AdContentReviewTag>>,
}

impl AdContentReviewBuilder {
    pub fn blocked_by_website(mut self, value: bool) -> Self {
        self.blocked_by_website = Some(value);
        self
    }

    pub fn status(mut self, value: AdContentReviewStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn tags(mut self, value: Vec<AdContentReviewTag>) -> Self {
        self.tags = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdContentReview`].
    /// This method will fail if any of the following fields are not set:
    /// - [`blocked_by_website`](AdContentReviewBuilder::blocked_by_website)
    /// - [`status`](AdContentReviewBuilder::status)
    /// - [`tags`](AdContentReviewBuilder::tags)
    pub fn build(self) -> Result<AdContentReview, BuildError> {
        Ok(AdContentReview {
            blocked_by_website: self
                .blocked_by_website
                .ok_or_else(|| BuildError::missing_field("blocked_by_website"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            tags: self.tags.ok_or_else(|| BuildError::missing_field("tags"))?,
        })
    }
}
