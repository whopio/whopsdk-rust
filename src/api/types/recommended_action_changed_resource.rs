pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RecommendedActionChangedResource {
    /// ID of the resource. A `variant` ID is prefixed `plan_` and a `promo_code` ID `promo_`.
    #[serde(default)]
    pub id: String,
    /// Type of the resource. New types can be added, so skip an entry whose `resource_type` you do not know.
    pub resource_type: RecommendedActionChangedResourceResourceType,
}

impl RecommendedActionChangedResource {
    pub fn builder() -> RecommendedActionChangedResourceBuilder {
        <RecommendedActionChangedResourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionChangedResourceBuilder {
    id: Option<String>,
    resource_type: Option<RecommendedActionChangedResourceResourceType>,
}

impl RecommendedActionChangedResourceBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn resource_type(mut self, value: RecommendedActionChangedResourceResourceType) -> Self {
        self.resource_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionChangedResource`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](RecommendedActionChangedResourceBuilder::id)
    /// - [`resource_type`](RecommendedActionChangedResourceBuilder::resource_type)
    pub fn build(self) -> Result<RecommendedActionChangedResource, BuildError> {
        Ok(RecommendedActionChangedResource {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            resource_type: self
                .resource_type
                .ok_or_else(|| BuildError::missing_field("resource_type"))?,
        })
    }
}
