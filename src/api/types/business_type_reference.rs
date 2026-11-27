pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BusinessTypeReference {
    /// Business type slug, such as `education`.
    #[serde(default)]
    pub id: String,
    /// Name of the business type in the viewer's language, such as `Education`.
    #[serde(default)]
    pub name: String,
}

impl BusinessTypeReference {
    pub fn builder() -> BusinessTypeReferenceBuilder {
        <BusinessTypeReferenceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BusinessTypeReferenceBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl BusinessTypeReferenceBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BusinessTypeReference`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](BusinessTypeReferenceBuilder::id)
    /// - [`name`](BusinessTypeReferenceBuilder::name)
    pub fn build(self) -> Result<BusinessTypeReference, BuildError> {
        Ok(BusinessTypeReference {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
