pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ChangeVariantMembershipsRequest {
    /// Use charge_now to charge the upgrade price difference for the rest of the current period. This requires payment:charge. Clear any scheduled variant change before using charge_now. Use none to switch without charging proration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proration_behavior: Option<ChangeVariantMembershipsRequestProrationBehavior>,
    /// The ID of the new variant, prefixed `plan_`.
    #[serde(default)]
    pub variant_id: String,
}

impl ChangeVariantMembershipsRequest {
    pub fn builder() -> ChangeVariantMembershipsRequestBuilder {
        <ChangeVariantMembershipsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChangeVariantMembershipsRequestBuilder {
    proration_behavior: Option<ChangeVariantMembershipsRequestProrationBehavior>,
    variant_id: Option<String>,
}

impl ChangeVariantMembershipsRequestBuilder {
    pub fn proration_behavior(
        mut self,
        value: ChangeVariantMembershipsRequestProrationBehavior,
    ) -> Self {
        self.proration_behavior = Some(value);
        self
    }

    pub fn variant_id(mut self, value: impl Into<String>) -> Self {
        self.variant_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ChangeVariantMembershipsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`variant_id`](ChangeVariantMembershipsRequestBuilder::variant_id)
    pub fn build(self) -> Result<ChangeVariantMembershipsRequest, BuildError> {
        Ok(ChangeVariantMembershipsRequest {
            proration_behavior: self.proration_behavior,
            variant_id: self
                .variant_id
                .ok_or_else(|| BuildError::missing_field("variant_id"))?,
        })
    }
}
