pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdatePartnerReferralRequestsRequest {
    /// Name of the referral link, up to 255 characters. Spaces at the start and end are removed. Send `null` to remove the name. An empty string does the same.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl UpdatePartnerReferralRequestsRequest {
    pub fn builder() -> UpdatePartnerReferralRequestsRequestBuilder {
        <UpdatePartnerReferralRequestsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePartnerReferralRequestsRequestBuilder {
    name: Option<String>,
}

impl UpdatePartnerReferralRequestsRequestBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdatePartnerReferralRequestsRequest`].
    pub fn build(self) -> Result<UpdatePartnerReferralRequestsRequest, BuildError> {
        Ok(UpdatePartnerReferralRequestsRequest { name: self.name })
    }
}
