pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProductDimensions {
    /// Height in the specified unit.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub height: f64,
    /// Length in the specified unit.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub length: f64,
    /// Unit of length, width, and height.
    pub unit: ProductDimensionsUnit,
    /// Width in the specified unit.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub width: f64,
}

impl ProductDimensions {
    pub fn builder() -> ProductDimensionsBuilder {
        <ProductDimensionsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProductDimensionsBuilder {
    height: Option<f64>,
    length: Option<f64>,
    unit: Option<ProductDimensionsUnit>,
    width: Option<f64>,
}

impl ProductDimensionsBuilder {
    pub fn height(mut self, value: f64) -> Self {
        self.height = Some(value);
        self
    }

    pub fn length(mut self, value: f64) -> Self {
        self.length = Some(value);
        self
    }

    pub fn unit(mut self, value: ProductDimensionsUnit) -> Self {
        self.unit = Some(value);
        self
    }

    pub fn width(mut self, value: f64) -> Self {
        self.width = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProductDimensions`].
    /// This method will fail if any of the following fields are not set:
    /// - [`height`](ProductDimensionsBuilder::height)
    /// - [`length`](ProductDimensionsBuilder::length)
    /// - [`unit`](ProductDimensionsBuilder::unit)
    /// - [`width`](ProductDimensionsBuilder::width)
    pub fn build(self) -> Result<ProductDimensions, BuildError> {
        Ok(ProductDimensions {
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
