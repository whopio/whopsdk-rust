pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteVerificationsResponse {
    /// Always `true`.
    #[serde(default)]
    pub deleted: bool,
    /// Verification profile ID, prefixed `idpf_`.
    #[serde(default)]
    pub id: String,
}

impl DeleteVerificationsResponse {
    pub fn builder() -> DeleteVerificationsResponseBuilder {
        <DeleteVerificationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteVerificationsResponseBuilder {
    deleted: Option<bool>,
    id: Option<String>,
}

impl DeleteVerificationsResponseBuilder {
    pub fn deleted(mut self, value: bool) -> Self {
        self.deleted = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeleteVerificationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deleted`](DeleteVerificationsResponseBuilder::deleted)
    /// - [`id`](DeleteVerificationsResponseBuilder::id)
    pub fn build(self) -> Result<DeleteVerificationsResponse, BuildError> {
        Ok(DeleteVerificationsResponse {
            deleted: self
                .deleted
                .ok_or_else(|| BuildError::missing_field("deleted"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
