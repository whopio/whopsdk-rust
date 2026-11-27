pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct IndustryTypeReference {
    /// The business type the industry type belongs to.
    #[serde(default)]
    pub business_type: BusinessTypeReference,
    /// Industry type slug, such as `equity_research`. With `business_type`, it identifies one industry type.
    #[serde(default)]
    pub id: String,
    /// Name of the industry type in the viewer's language, such as `Equity research`.
    #[serde(default)]
    pub name: String,
}

impl IndustryTypeReference {
    pub fn builder() -> IndustryTypeReferenceBuilder {
        <IndustryTypeReferenceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct IndustryTypeReferenceBuilder {
    business_type: Option<BusinessTypeReference>,
    id: Option<String>,
    name: Option<String>,
}

impl IndustryTypeReferenceBuilder {
    pub fn business_type(mut self, value: BusinessTypeReference) -> Self {
        self.business_type = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`IndustryTypeReference`].
    /// This method will fail if any of the following fields are not set:
    /// - [`business_type`](IndustryTypeReferenceBuilder::business_type)
    /// - [`id`](IndustryTypeReferenceBuilder::id)
    /// - [`name`](IndustryTypeReferenceBuilder::name)
    pub fn build(self) -> Result<IndustryTypeReference, BuildError> {
        Ok(IndustryTypeReference {
            business_type: self
                .business_type
                .ok_or_else(|| BuildError::missing_field("business_type"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
