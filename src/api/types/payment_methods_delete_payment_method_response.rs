pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeletePaymentMethodResponse {
    /// Always true.
    #[serde(default)]
    pub deleted: bool,
    /// The ID of the deleted payment method.
    #[serde(default)]
    pub id: String,
}

impl DeletePaymentMethodResponse {
    pub fn builder() -> DeletePaymentMethodResponseBuilder {
        <DeletePaymentMethodResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeletePaymentMethodResponseBuilder {
    deleted: Option<bool>,
    id: Option<String>,
}

impl DeletePaymentMethodResponseBuilder {
    pub fn deleted(mut self, value: bool) -> Self {
        self.deleted = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeletePaymentMethodResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deleted`](DeletePaymentMethodResponseBuilder::deleted)
    /// - [`id`](DeletePaymentMethodResponseBuilder::id)
    pub fn build(self) -> Result<DeletePaymentMethodResponse, BuildError> {
        Ok(DeletePaymentMethodResponse {
            deleted: self
                .deleted
                .ok_or_else(|| BuildError::missing_field("deleted"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
