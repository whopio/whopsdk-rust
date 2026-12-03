pub use crate::prelude::*;

/// Dimensions of one item, excluding packaging. Replaces all dimensions. Send `null` to clear them.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateProductsRequestDimensions {
    /// Item height in the specified unit.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub height: f64,
    /// Item length in the specified unit.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub length: f64,
    /// Unit for length, width, and height.
    pub unit: UpdateProductsRequestDimensionsUnit,
    /// Item width in the specified unit.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub width: f64,
}

impl UpdateProductsRequestDimensions {
    pub fn builder() -> UpdateProductsRequestDimensionsBuilder {
        <UpdateProductsRequestDimensionsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateProductsRequestDimensionsBuilder {
    height: Option<f64>,
    length: Option<f64>,
    unit: Option<UpdateProductsRequestDimensionsUnit>,
    width: Option<f64>,
}

impl UpdateProductsRequestDimensionsBuilder {
    pub fn height(mut self, value: f64) -> Self {
        self.height = Some(value);
        self
    }

    pub fn length(mut self, value: f64) -> Self {
        self.length = Some(value);
        self
    }

    pub fn unit(mut self, value: UpdateProductsRequestDimensionsUnit) -> Self {
        self.unit = Some(value);
        self
    }

    pub fn width(mut self, value: f64) -> Self {
        self.width = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateProductsRequestDimensions`].
    /// This method will fail if any of the following fields are not set:
    /// - [`height`](UpdateProductsRequestDimensionsBuilder::height)
    /// - [`length`](UpdateProductsRequestDimensionsBuilder::length)
    /// - [`unit`](UpdateProductsRequestDimensionsBuilder::unit)
    /// - [`width`](UpdateProductsRequestDimensionsBuilder::width)
    pub fn build(self) -> Result<UpdateProductsRequestDimensions, BuildError> {
        Ok(UpdateProductsRequestDimensions {
            height: self
                .height
                .ok_or_else(|| BuildError::missing_field("height"))?,
            length: self
                .length
                .ok_or_else(|| BuildError::missing_field("length"))?,
            unit: self.unit.ok_or_else(|| BuildError::missing_field("unit"))?,
            width: self
                .width
                .ok_or_else(|| BuildError::missing_field("width"))?,
        })
    }
}
