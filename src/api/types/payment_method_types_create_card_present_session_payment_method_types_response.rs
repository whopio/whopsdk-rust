pub use crate::prelude::*;

/// A short-lived provider grant for collecting one payment method type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateCardPresentSessionPaymentMethodTypesResponse {
    pub object: CreateCardPresentSessionPaymentMethodTypesResponseObject,
    pub session: PaymentMethodTypeSessionCardPresent,
    pub r#type: CreateCardPresentSessionPaymentMethodTypesResponseType,
}

impl CreateCardPresentSessionPaymentMethodTypesResponse {
    pub fn builder() -> CreateCardPresentSessionPaymentMethodTypesResponseBuilder {
        <CreateCardPresentSessionPaymentMethodTypesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCardPresentSessionPaymentMethodTypesResponseBuilder {
    object: Option<CreateCardPresentSessionPaymentMethodTypesResponseObject>,
    session: Option<PaymentMethodTypeSessionCardPresent>,
    r#type: Option<CreateCardPresentSessionPaymentMethodTypesResponseType>,
}

impl CreateCardPresentSessionPaymentMethodTypesResponseBuilder {
    pub fn object(
        mut self,
        value: CreateCardPresentSessionPaymentMethodTypesResponseObject,
    ) -> Self {
        self.object = Some(value);
        self
    }

    pub fn session(mut self, value: PaymentMethodTypeSessionCardPresent) -> Self {
        self.session = Some(value);
        self
    }

    pub fn r#type(mut self, value: CreateCardPresentSessionPaymentMethodTypesResponseType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateCardPresentSessionPaymentMethodTypesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`object`](CreateCardPresentSessionPaymentMethodTypesResponseBuilder::object)
    /// - [`session`](CreateCardPresentSessionPaymentMethodTypesResponseBuilder::session)
    /// - [`r#type`](CreateCardPresentSessionPaymentMethodTypesResponseBuilder::r#type)
    pub fn build(self) -> Result<CreateCardPresentSessionPaymentMethodTypesResponse, BuildError> {
        Ok(CreateCardPresentSessionPaymentMethodTypesResponse {
            object: self
                .object
                .ok_or_else(|| BuildError::missing_field("object"))?,
            session: self
                .session
                .ok_or_else(|| BuildError::missing_field("session"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
