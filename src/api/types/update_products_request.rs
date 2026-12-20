pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateProductsRequest {
    /// A wide image for the product, shown on the product page and on listing cards. Pass `{ id }` for an existing attachment or `{ direct_upload_id }` for a completed direct upload; `null` removes it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner_image: Option<UpdateProductsRequestBannerImage>,
    /// A written description displayed on the product page. Maximum 1,500 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Dimensions of one item, excluding packaging. Replaces all dimensions. Send `null` to clear them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimensions: Option<UpdateProductsRequestDimensions>,
    /// Images or videos displayed in the product gallery, in display order. Replaces the existing gallery. Send an empty array to clear it; omit or pass null to leave it unchanged. A banner image does not populate the gallery.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gallery_images: Option<Vec<UpdateProductsRequestGalleryImagesItem>>,
    /// A short marketing headline for the product page. Maximum 80 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headline: Option<String>,
    /// Labels used to group products into collections. Replaces the existing labels. Send an empty array to clear them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<String>>,
    /// Custom key-value pairs to store on the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
    /// Tax code ID, prefixed `ptc_`, or a tax code such as `SOFTWARE_B2B`. Whop uses it only on direct sales when the account's `tax_remitted_by` is `self`. Send `null` to remove the code. See [Product Tax Codes](/api-reference/products/tax-codes).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_tax_code_id: Option<String>,
    /// Deprecated: use `/api/v1/automations` to welcome new members. Whether to send an automated welcome message in a support chat when a user joins this product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_welcome_message: Option<bool>,
    /// Category of what the product sells. Whop uses it to choose the tax code of the product. On direct sales when the account's `tax_remitted_by` is `self`, a tax code on the product or the account takes priority. See [Tax Categories](/api-reference/products/tax-categories) for the meaning of each value. You cannot remove a category after you set it. A `null` value returns a `400`. If Whop set the category, an update that sends a different category returns a `409` with the code `tax_category_set_by_whop`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_category: Option<UpdateProductsRequestTaxCategory>,
    /// The display name of the product. Maximum 80 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Whether customers can transfer their memberships to another user from their billing portal. Defaults to `true`. When `false`, buyers cannot create transfer links. You can still transfer memberships on their behalf.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transferable: Option<bool>,
    /// Whether the product is visible to customers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<String>,
    /// Weight of one item, excluding packaging. Replaces the whole weight. Send `null` to clear it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<UpdateProductsRequestWeight>,
}

impl UpdateProductsRequest {
    pub fn builder() -> UpdateProductsRequestBuilder {
        <UpdateProductsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateProductsRequestBuilder {
    banner_image: Option<UpdateProductsRequestBannerImage>,
    description: Option<String>,
    dimensions: Option<UpdateProductsRequestDimensions>,
    gallery_images: Option<Vec<UpdateProductsRequestGalleryImagesItem>>,
    headline: Option<String>,
    labels: Option<Vec<String>>,
    metadata: Option<HashMap<String, serde_json::Value>>,
    product_tax_code_id: Option<String>,
    send_welcome_message: Option<bool>,
    tax_category: Option<UpdateProductsRequestTaxCategory>,
    title: Option<String>,
    transferable: Option<bool>,
    visibility: Option<String>,
    weight: Option<UpdateProductsRequestWeight>,
}

impl UpdateProductsRequestBuilder {
    pub fn banner_image(mut self, value: UpdateProductsRequestBannerImage) -> Self {
        self.banner_image = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn dimensions(mut self, value: UpdateProductsRequestDimensions) -> Self {
        self.dimensions = Some(value);
        self
    }

    pub fn gallery_images(mut self, value: Vec<UpdateProductsRequestGalleryImagesItem>) -> Self {
        self.gallery_images = Some(value);
        self
    }

    pub fn headline(mut self, value: impl Into<String>) -> Self {
        self.headline = Some(value.into());
        self
    }

    pub fn labels(mut self, value: Vec<String>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn metadata(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn product_tax_code_id(mut self, value: impl Into<String>) -> Self {
        self.product_tax_code_id = Some(value.into());
        self
    }

    pub fn send_welcome_message(mut self, value: bool) -> Self {
        self.send_welcome_message = Some(value);
        self
    }

    pub fn tax_category(mut self, value: UpdateProductsRequestTaxCategory) -> Self {
        self.tax_category = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn transferable(mut self, value: bool) -> Self {
        self.transferable = Some(value);
        self
    }

    pub fn visibility(mut self, value: impl Into<String>) -> Self {
        self.visibility = Some(value.into());
        self
    }

    pub fn weight(mut self, value: UpdateProductsRequestWeight) -> Self {
        self.weight = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateProductsRequest`].
    pub fn build(self) -> Result<UpdateProductsRequest, BuildError> {
        Ok(UpdateProductsRequest {
            banner_image: self.banner_image,
            description: self.description,
            dimensions: self.dimensions,
            gallery_images: self.gallery_images,
            headline: self.headline,
            labels: self.labels,
            metadata: self.metadata,
            product_tax_code_id: self.product_tax_code_id,
            send_welcome_message: self.send_welcome_message,
            tax_category: self.tax_category,
            title: self.title,
            transferable: self.transferable,
            visibility: self.visibility,
            weight: self.weight,
        })
    }
}
