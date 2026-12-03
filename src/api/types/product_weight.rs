pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProductWeight {
    /// Unit of weight.
    pub unit: ProductWeightUnit,
    /// Weight in the specified unit.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub value: f64,
}

impl ProductWeight {
    pub fn builder() -> ProductWeightBuilder {
        <ProductWeightBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProductWeightBuilder {
    unit: Option<ProductWeightUnit>,
    value: Option<f64>,
}

impl ProductWeightBuilder {
    pub fn unit(mut self, value: ProductWeightUnit) -> Self {
        self.unit = Some(value);
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProductWeight`].
    /// This method will fail if any of the following fields are not set:
    /// - [`unit`](ProductWeightBuilder::unit)
    /// - [`value`](ProductWeightBuilder::value)
    pub fn build(self) -> Result<ProductWeight, BuildError> {
        Ok(ProductWeight {
            unit: self.unit.ok_or_else(|| BuildError::missing_field("unit"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
