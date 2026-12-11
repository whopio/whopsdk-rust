pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct LatestMembershipVariantChange {
    /// When the change was requested, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// The proration payment, prefixed `pay_`.
    #[serde(default)]
    pub payment_id: String,
    /// `pending` while payment or application is unresolved, `applied` once the variant changes, or `failed` if the charge failed or was canceled. Whop keeps reconciling unresolved payments after 24 hours and refunds any capture after that window. `refund_processing`, `refunded`, and `refund_failed` mean the charge succeeded but the change could not apply.
    pub status: LatestMembershipVariantChangeStatus,
    /// The requested variant, prefixed `plan_`.
    #[serde(default)]
    pub variant_id: String,
}

impl LatestMembershipVariantChange {
    pub fn builder() -> LatestMembershipVariantChangeBuilder {
        <LatestMembershipVariantChangeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LatestMembershipVariantChangeBuilder {
    created_at: Option<String>,
    payment_id: Option<String>,
    status: Option<LatestMembershipVariantChangeStatus>,
    variant_id: Option<String>,
}

impl LatestMembershipVariantChangeBuilder {
    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn payment_id(mut self, value: impl Into<String>) -> Self {
        self.payment_id = Some(value.into());
        self
    }

    pub fn status(mut self, value: LatestMembershipVariantChangeStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn variant_id(mut self, value: impl Into<String>) -> Self {
        self.variant_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`LatestMembershipVariantChange`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_at`](LatestMembershipVariantChangeBuilder::created_at)
    /// - [`payment_id`](LatestMembershipVariantChangeBuilder::payment_id)
    /// - [`status`](LatestMembershipVariantChangeBuilder::status)
    /// - [`variant_id`](LatestMembershipVariantChangeBuilder::variant_id)
    pub fn build(self) -> Result<LatestMembershipVariantChange, BuildError> {
        Ok(LatestMembershipVariantChange {
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            payment_id: self
                .payment_id
                .ok_or_else(|| BuildError::missing_field("payment_id"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            variant_id: self
                .variant_id
                .ok_or_else(|| BuildError::missing_field("variant_id"))?,
        })
    }
}
