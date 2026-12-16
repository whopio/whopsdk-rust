pub use crate::prelude::*;

/// Name matching for this PayPal login session on a business account.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreatePaypalLinkSessionsRequestNameMatch {
    /// Minimum name match score on a scale from 0 to 1. Use a higher value for a stricter match. Only applies when `on_mismatch` is `reject`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub minimum_similarity: Option<f64>,
    /// Use `reject` to require a name match or `accept` to skip matching for this session.
    pub on_mismatch: CreatePaypalLinkSessionsRequestNameMatchOnMismatch,
}

impl CreatePaypalLinkSessionsRequestNameMatch {
    pub fn builder() -> CreatePaypalLinkSessionsRequestNameMatchBuilder {
        <CreatePaypalLinkSessionsRequestNameMatchBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreatePaypalLinkSessionsRequestNameMatchBuilder {
    minimum_similarity: Option<f64>,
    on_mismatch: Option<CreatePaypalLinkSessionsRequestNameMatchOnMismatch>,
}

impl CreatePaypalLinkSessionsRequestNameMatchBuilder {
    pub fn minimum_similarity(mut self, value: f64) -> Self {
        self.minimum_similarity = Some(value);
        self
    }

    pub fn on_mismatch(
        mut self,
        value: CreatePaypalLinkSessionsRequestNameMatchOnMismatch,
    ) -> Self {
        self.on_mismatch = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreatePaypalLinkSessionsRequestNameMatch`].
    /// This method will fail if any of the following fields are not set:
    /// - [`on_mismatch`](CreatePaypalLinkSessionsRequestNameMatchBuilder::on_mismatch)
    pub fn build(self) -> Result<CreatePaypalLinkSessionsRequestNameMatch, BuildError> {
        Ok(CreatePaypalLinkSessionsRequestNameMatch {
            minimum_similarity: self.minimum_similarity,
            on_mismatch: self
                .on_mismatch
                .ok_or_else(|| BuildError::missing_field("on_mismatch"))?,
        })
    }
}
