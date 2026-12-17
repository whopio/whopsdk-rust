pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BanMembersRequest {
    /// A note about the ban, in your own words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_reason: Option<String>,
    /// Whether to delete the member's posts on the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delete_posts: Option<bool>,
    /// Ban the member from this product only, prefixed `prod_`. The member keeps their other memberships. Leave it out to ban the member from the whole account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    /// Why the member is banned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<BanMembersRequestReason>,
}

impl BanMembersRequest {
    pub fn builder() -> BanMembersRequestBuilder {
        <BanMembersRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BanMembersRequestBuilder {
    custom_reason: Option<String>,
    delete_posts: Option<bool>,
    product_id: Option<String>,
    reason: Option<BanMembersRequestReason>,
}

impl BanMembersRequestBuilder {
    pub fn custom_reason(mut self, value: impl Into<String>) -> Self {
        self.custom_reason = Some(value.into());
        self
    }

    pub fn delete_posts(mut self, value: bool) -> Self {
        self.delete_posts = Some(value);
        self
    }

    pub fn product_id(mut self, value: impl Into<String>) -> Self {
        self.product_id = Some(value.into());
        self
    }

    pub fn reason(mut self, value: BanMembersRequestReason) -> Self {
        self.reason = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BanMembersRequest`].
    pub fn build(self) -> Result<BanMembersRequest, BuildError> {
        Ok(BanMembersRequest {
            custom_reason: self.custom_reason,
            delete_posts: self.delete_posts,
            product_id: self.product_id,
            reason: self.reason,
        })
    }
}
