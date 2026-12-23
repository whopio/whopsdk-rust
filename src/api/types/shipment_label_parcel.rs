pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ShipmentLabelParcel {
    /// The unit of `length`, `width` and `height`.
    pub dimension_unit: ShipmentLabelParcelDimensionUnit,
    /// The parcel's height.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub height: f64,
    /// The parcel's length.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub length: f64,
    /// How the parcel is packed. A `poly_mailer` sent without a `height` is rated at the carriers' minimum height.
    pub package_type: ShipmentLabelParcelPackageType,
    /// The parcel's weight.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub weight: f64,
    /// The unit of `weight`.
    pub weight_unit: ShipmentLabelParcelWeightUnit,
    /// The parcel's width.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub width: f64,
}

impl ShipmentLabelParcel {
    pub fn builder() -> ShipmentLabelParcelBuilder {
        <ShipmentLabelParcelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ShipmentLabelParcelBuilder {
    dimension_unit: Option<ShipmentLabelParcelDimensionUnit>,
    height: Option<f64>,
    length: Option<f64>,
    package_type: Option<ShipmentLabelParcelPackageType>,
    weight: Option<f64>,
    weight_unit: Option<ShipmentLabelParcelWeightUnit>,
    width: Option<f64>,
}

impl ShipmentLabelParcelBuilder {
    pub fn dimension_unit(mut self, value: ShipmentLabelParcelDimensionUnit) -> Self {
        self.dimension_unit = Some(value);
        self
    }

    pub fn height(mut self, value: f64) -> Self {
        self.height = Some(value);
        self
    }

    pub fn length(mut self, value: f64) -> Self {
        self.length = Some(value);
        self
    }

    pub fn package_type(mut self, value: ShipmentLabelParcelPackageType) -> Self {
        self.package_type = Some(value);
        self
    }

    pub fn weight(mut self, value: f64) -> Self {
        self.weight = Some(value);
        self
    }

    pub fn weight_unit(mut self, value: ShipmentLabelParcelWeightUnit) -> Self {
        self.weight_unit = Some(value);
        self
    }

    pub fn width(mut self, value: f64) -> Self {
        self.width = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ShipmentLabelParcel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`dimension_unit`](ShipmentLabelParcelBuilder::dimension_unit)
    /// - [`height`](ShipmentLabelParcelBuilder::height)
    /// - [`length`](ShipmentLabelParcelBuilder::length)
    /// - [`package_type`](ShipmentLabelParcelBuilder::package_type)
    /// - [`weight`](ShipmentLabelParcelBuilder::weight)
    /// - [`weight_unit`](ShipmentLabelParcelBuilder::weight_unit)
    /// - [`width`](ShipmentLabelParcelBuilder::width)
    pub fn build(self) -> Result<ShipmentLabelParcel, BuildError> {
        Ok(ShipmentLabelParcel {
            dimension_unit: self
                .dimension_unit
                .ok_or_else(|| BuildError::missing_field("dimension_unit"))?,
            height: self
                .height
                .ok_or_else(|| BuildError::missing_field("height"))?,
            length: self
                .length
                .ok_or_else(|| BuildError::missing_field("length"))?,
            package_type: self
                .package_type
                .ok_or_else(|| BuildError::missing_field("package_type"))?,
            weight: self
                .weight
                .ok_or_else(|| BuildError::missing_field("weight"))?,
            weight_unit: self
                .weight_unit
                .ok_or_else(|| BuildError::missing_field("weight_unit"))?,
            width: self
                .width
                .ok_or_else(|| BuildError::missing_field("width"))?,
        })
    }
}
