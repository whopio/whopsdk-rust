pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UnbanMembersRequest {
    /// Remove only the ban from this product, prefixed `prod_`. Leave it out to remove every ban the member has on the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
}

impl UnbanMembersRequest {
    pub fn builder() -> UnbanMembersRequestBuilder {
        <UnbanMembersRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UnbanMembersRequestBuilder {
    product_id: Option<String>,
}

impl UnbanMembersRequestBuilder {
    pub fn product_id(mut self, value: impl Into<String>) -> Self {
        self.product_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UnbanMembersRequest`].
    pub fn build(self) -> Result<UnbanMembersRequest, BuildError> {
        Ok(UnbanMembersRequest {
            product_id: self.product_id,
        })
    }
}
