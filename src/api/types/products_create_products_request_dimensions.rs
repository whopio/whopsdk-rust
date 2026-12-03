pub use crate::prelude::*;

/// Dimensions of one item, excluding packaging. Replaces all dimensions. Send `null` to clear them.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateProductsRequestDimensions {
    /// Item height in the specified unit.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub height: f64,
    /// Item length in the specified unit.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub length: f64,
    /// Unit for length, width, and height.
    pub unit: CreateProductsRequestDimensionsUnit,
    /// Item width in the specified unit.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub width: f64,
}

impl CreateProductsRequestDimensions {
    pub fn builder() -> CreateProductsRequestDimensionsBuilder {
        <CreateProductsRequestDimensionsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateProductsRequestDimensionsBuilder {
    height: Option<f64>,
    length: Option<f64>,
    unit: Option<CreateProductsRequestDimensionsUnit>,
    width: Option<f64>,
}

impl CreateProductsRequestDimensionsBuilder {
    pub fn height(mut self, value: f64) -> Self {
        self.height = Some(value);
        self
    }

    pub fn length(mut self, value: f64) -> Self {
        self.length = Some(value);
        self
    }

    pub fn unit(mut self, value: CreateProductsRequestDimensionsUnit) -> Self {
        self.unit = Some(value);
        self
    }

    pub fn width(mut self, value: f64) -> Self {
        self.width = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateProductsRequestDimensions`].
    /// This method will fail if any of the following fields are not set:
    /// - [`height`](CreateProductsRequestDimensionsBuilder::height)
    /// - [`length`](CreateProductsRequestDimensionsBuilder::length)
    /// - [`unit`](CreateProductsRequestDimensionsBuilder::unit)
    /// - [`width`](CreateProductsRequestDimensionsBuilder::width)
    pub fn build(self) -> Result<CreateProductsRequestDimensions, BuildError> {
        Ok(CreateProductsRequestDimensions {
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
