pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProductPageConfig {
    /// Accent color of the product page. `null` when the product page uses the default color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent_color: Option<ProductPageConfigAccentColor>,
    /// Whether the product page shows customer reviews.
    #[serde(default)]
    pub show_reviews: bool,
    /// Whether the product page shows a sale banner above the page.
    #[serde(default)]
    pub show_sale_banner: bool,
    /// Discount the product page shows next to a struck-through price, as a percent, where `20` means 20%. `null` when no discount is shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub strike_through_percentage: Option<f64>,
}

impl ProductPageConfig {
    pub fn builder() -> ProductPageConfigBuilder {
        <ProductPageConfigBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProductPageConfigBuilder {
    accent_color: Option<ProductPageConfigAccentColor>,
    show_reviews: Option<bool>,
    show_sale_banner: Option<bool>,
    strike_through_percentage: Option<f64>,
}

impl ProductPageConfigBuilder {
    pub fn accent_color(mut self, value: ProductPageConfigAccentColor) -> Self {
        self.accent_color = Some(value);
        self
    }

    pub fn show_reviews(mut self, value: bool) -> Self {
        self.show_reviews = Some(value);
        self
    }

    pub fn show_sale_banner(mut self, value: bool) -> Self {
        self.show_sale_banner = Some(value);
        self
    }

    pub fn strike_through_percentage(mut self, value: f64) -> Self {
        self.strike_through_percentage = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProductPageConfig`].
    /// This method will fail if any of the following fields are not set:
    /// - [`show_reviews`](ProductPageConfigBuilder::show_reviews)
    /// - [`show_sale_banner`](ProductPageConfigBuilder::show_sale_banner)
    pub fn build(self) -> Result<ProductPageConfig, BuildError> {
        Ok(ProductPageConfig {
            accent_color: self.accent_color,
            show_reviews: self
                .show_reviews
                .ok_or_else(|| BuildError::missing_field("show_reviews"))?,
            show_sale_banner: self
                .show_sale_banner
                .ok_or_else(|| BuildError::missing_field("show_sale_banner"))?,
            strike_through_percentage: self.strike_through_percentage,
        })
    }
}
