pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateQuoteShipmentsRequestParcel {
    pub dimension_unit: CreateQuoteShipmentsRequestParcelDimensionUnit,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub height: Option<f64>,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub length: f64,
    /// Defaults to `box`. A `poly_mailer` needs no `height`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package_type: Option<CreateQuoteShipmentsRequestParcelPackageType>,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub weight: f64,
    pub weight_unit: CreateQuoteShipmentsRequestParcelWeightUnit,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub width: f64,
}

impl CreateQuoteShipmentsRequestParcel {
    pub fn builder() -> CreateQuoteShipmentsRequestParcelBuilder {
        <CreateQuoteShipmentsRequestParcelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateQuoteShipmentsRequestParcelBuilder {
    dimension_unit: Option<CreateQuoteShipmentsRequestParcelDimensionUnit>,
    height: Option<f64>,
    length: Option<f64>,
    package_type: Option<CreateQuoteShipmentsRequestParcelPackageType>,
    weight: Option<f64>,
    weight_unit: Option<CreateQuoteShipmentsRequestParcelWeightUnit>,
    width: Option<f64>,
}

impl CreateQuoteShipmentsRequestParcelBuilder {
    pub fn dimension_unit(mut self, value: CreateQuoteShipmentsRequestParcelDimensionUnit) -> Self {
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

    pub fn package_type(mut self, value: CreateQuoteShipmentsRequestParcelPackageType) -> Self {
        self.package_type = Some(value);
        self
    }

    pub fn weight(mut self, value: f64) -> Self {
        self.weight = Some(value);
        self
    }

    pub fn weight_unit(mut self, value: CreateQuoteShipmentsRequestParcelWeightUnit) -> Self {
        self.weight_unit = Some(value);
        self
    }

    pub fn width(mut self, value: f64) -> Self {
        self.width = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateQuoteShipmentsRequestParcel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`dimension_unit`](CreateQuoteShipmentsRequestParcelBuilder::dimension_unit)
    /// - [`length`](CreateQuoteShipmentsRequestParcelBuilder::length)
    /// - [`weight`](CreateQuoteShipmentsRequestParcelBuilder::weight)
    /// - [`weight_unit`](CreateQuoteShipmentsRequestParcelBuilder::weight_unit)
    /// - [`width`](CreateQuoteShipmentsRequestParcelBuilder::width)
    pub fn build(self) -> Result<CreateQuoteShipmentsRequestParcel, BuildError> {
        Ok(CreateQuoteShipmentsRequestParcel {
            dimension_unit: self
                .dimension_unit
                .ok_or_else(|| BuildError::missing_field("dimension_unit"))?,
            height: self.height,
            length: self
                .length
                .ok_or_else(|| BuildError::missing_field("length"))?,
            package_type: self.package_type,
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
