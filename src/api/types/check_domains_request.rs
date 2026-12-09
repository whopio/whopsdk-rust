pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CheckDomainsRequest {
    /// Whether to also start a new pixel audit of a site Whop has audited before. A site is audited at most once an hour, as `pixel.audit.next_check_at` shows. With `domain:read` but not `domain:manage`, the check only starts the audit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pixel_audit: Option<bool>,
}

impl CheckDomainsRequest {
    pub fn builder() -> CheckDomainsRequestBuilder {
        <CheckDomainsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CheckDomainsRequestBuilder {
    pixel_audit: Option<bool>,
}

impl CheckDomainsRequestBuilder {
    pub fn pixel_audit(mut self, value: bool) -> Self {
        self.pixel_audit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CheckDomainsRequest`].
    pub fn build(self) -> Result<CheckDomainsRequest, BuildError> {
        Ok(CheckDomainsRequest {
            pixel_audit: self.pixel_audit,
        })
    }
}
