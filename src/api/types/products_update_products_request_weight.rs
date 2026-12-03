pub use crate::prelude::*;

/// Weight of one item, excluding packaging. Replaces the whole weight. Send `null` to clear it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateProductsRequestWeight {
    /// Unit of weight.
    pub unit: UpdateProductsRequestWeightUnit,
    /// Weight in the specified unit, with up to six decimal places.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub value: f64,
}

impl UpdateProductsRequestWeight {
    pub fn builder() -> UpdateProductsRequestWeightBuilder {
        <UpdateProductsRequestWeightBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateProductsRequestWeightBuilder {
    unit: Option<UpdateProductsRequestWeightUnit>,
    value: Option<f64>,
}

impl UpdateProductsRequestWeightBuilder {
    pub fn unit(mut self, value: UpdateProductsRequestWeightUnit) -> Self {
        self.unit = Some(value);
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateProductsRequestWeight`].
    /// This method will fail if any of the following fields are not set:
    /// - [`unit`](UpdateProductsRequestWeightBuilder::unit)
    /// - [`value`](UpdateProductsRequestWeightBuilder::value)
    pub fn build(self) -> Result<UpdateProductsRequestWeight, BuildError> {
        Ok(UpdateProductsRequestWeight {
            unit: self.unit.ok_or_else(|| BuildError::missing_field("unit"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
