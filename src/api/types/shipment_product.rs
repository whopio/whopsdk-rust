pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ShipmentProduct {
    /// Product ID, prefixed `prod_`.
    #[serde(default)]
    pub id: String,
    /// The image of the variant that was bought, or the first image in the product's gallery. `null` when neither has an image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// Product display name.
    #[serde(default)]
    pub title: String,
}

impl ShipmentProduct {
    pub fn builder() -> ShipmentProductBuilder {
        <ShipmentProductBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ShipmentProductBuilder {
    id: Option<String>,
    image_url: Option<String>,
    title: Option<String>,
}

impl ShipmentProductBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn image_url(mut self, value: impl Into<String>) -> Self {
        self.image_url = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ShipmentProduct`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](ShipmentProductBuilder::id)
    /// - [`title`](ShipmentProductBuilder::title)
    pub fn build(self) -> Result<ShipmentProduct, BuildError> {
        Ok(ShipmentProduct {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            image_url: self.image_url,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
        })
    }
}
