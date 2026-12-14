pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateQuoteShipmentsResponse {
    #[serde(default)]
    pub data: Vec<ShipmentRate>,
}

impl CreateQuoteShipmentsResponse {
    pub fn builder() -> CreateQuoteShipmentsResponseBuilder {
        <CreateQuoteShipmentsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateQuoteShipmentsResponseBuilder {
    data: Option<Vec<ShipmentRate>>,
}

impl CreateQuoteShipmentsResponseBuilder {
    pub fn data(mut self, value: Vec<ShipmentRate>) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateQuoteShipmentsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](CreateQuoteShipmentsResponseBuilder::data)
    pub fn build(self) -> Result<CreateQuoteShipmentsResponse, BuildError> {
        Ok(CreateQuoteShipmentsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
