pub use crate::prelude::*;

/// Weight of one item, excluding packaging. Replaces the whole weight. Send `null` to clear it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateProductsRequestWeight {
    /// Unit of weight.
    pub unit: CreateProductsRequestWeightUnit,
    /// Weight in the specified unit, with up to six decimal places.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub value: f64,
}

impl CreateProductsRequestWeight {
    pub fn builder() -> CreateProductsRequestWeightBuilder {
        <CreateProductsRequestWeightBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateProductsRequestWeightBuilder {
    unit: Option<CreateProductsRequestWeightUnit>,
    value: Option<f64>,
}

impl CreateProductsRequestWeightBuilder {
    pub fn unit(mut self, value: CreateProductsRequestWeightUnit) -> Self {
        self.unit = Some(value);
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateProductsRequestWeight`].
    /// This method will fail if any of the following fields are not set:
    /// - [`unit`](CreateProductsRequestWeightBuilder::unit)
    /// - [`value`](CreateProductsRequestWeightBuilder::value)
    pub fn build(self) -> Result<CreateProductsRequestWeight, BuildError> {
        Ok(CreateProductsRequestWeight {
            unit: self.unit.ok_or_else(|| BuildError::missing_field("unit"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
