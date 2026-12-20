pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Product {
    /// Account that sells this product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<HashMap<String, serde_json::Value>>,
    /// Average star rating across published reviews for this product, from `1.0` to `5.0`. Returns `0.0` when no published-review rating is available.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub average_review_rating: f64,
    /// Business type the product belongs to. It comes from the product's category, and is the account's own business type when the category allows it. See the [business types and industries glossary](/api-reference/accounts/account#business-types-and-industries-glossary) for valid values. `null` when neither is classified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_type: Option<String>,
    /// Whether checkout collects a shipping address, so the product ships physically. Fulfillment apps use it to skip digital items in mixed carts.
    #[serde(default)]
    pub collect_shipping_address: bool,
    /// When the product was created, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// Call-to-action button label shown on the product purchase page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_cta: Option<ProductCustomCta>,
    /// URL the call-to-action button links to instead of checkout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_cta_url: Option<String>,
    /// Custom text label on customer's bank statement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_statement_descriptor: Option<String>,
    /// Buyable variant to show and check out with. The configured default when that variant is buyable, otherwise the first buyable variant in product-page order. `null` when none is buyable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_variant: Option<ProductPublicVariant>,
    /// Written description displayed on the product page. `null` if none is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Dimensions of one item, excluding packaging, in the supplied unit. `null` if no dimensions are set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimensions: Option<ProductDimensions>,
    #[serde(default)]
    pub experiences: Vec<ProductExperience>,
    /// External identifier stored on the product for your own reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_identifier: Option<String>,
    #[serde(default)]
    pub faq: Vec<ProductFaq>,
    #[serde(default)]
    pub gallery_images: Vec<ProductGalleryImage>,
    /// Commission rate affiliates earn through the global affiliate program.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub global_affiliate_percentage: Option<f64>,
    /// Enrollment status in the global affiliate program.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_affiliate_status: Option<ProductGlobalAffiliateStatus>,
    /// Short marketing headline displayed on product page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headline: Option<String>,
    /// Product ID, prefixed `prod_`.
    #[serde(default)]
    pub id: String,
    /// Industry type the product belongs to, within its `business_type`. It comes from the product's category, and is the account's own industry type when the category allows it. `null` when neither is classified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry_type: Option<String>,
    #[serde(default)]
    pub labels: Vec<String>,
    /// Logo image URL shown on product pages and in search results. `null` when the product has no logo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
    /// Listing state on the whop.com marketplace. `pending_review` means submitted and awaiting review; `live_marketplace` means approved and discoverable.
    pub marketplace_status: ProductMarketplaceStatus,
    /// Commission rate members earn through the member affiliate program.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub member_affiliate_percentage: Option<f64>,
    /// Enrollment status in the member affiliate program.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_affiliate_status: Option<ProductMemberAffiliateStatus>,
    /// Active memberships for this product; 0 if public member counts are disabled.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub member_count: f64,
    /// Custom key-value pairs stored on the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
    /// User who owns the account selling this product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_user: Option<HashMap<String, serde_json::Value>>,
    /// Display settings of the product page.
    #[serde(default)]
    pub product_page_config: ProductPageConfig,
    /// Tax code for this product. Whop uses it only on direct sales when the account's `tax_remitted_by` is `self`. `null` when the product has no tax code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_tax_code: Option<HashMap<String, serde_json::Value>>,
    /// Published customer reviews for this product.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub published_reviews_count: f64,
    /// URL slug for the product's public link.
    #[serde(default)]
    pub route: String,
    /// Category of what the product sells. Whop uses it to choose the tax code of the product. On direct sales when the account's `tax_remitted_by` is `self`, a tax code on the product or the account takes priority. See [Tax Categories](/api-reference/products/tax-categories) for the meaning of each value. `null` when the product has no category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_category: Option<ProductTaxCategory>,
    /// Who set `tax_category`. `self` means that the account set it. The account can change it. `whop` means that Whop set it. An update that sends a different category returns a `409`. `null` when `tax_category` is `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_category_set_by: Option<ProductTaxCategorySetBy>,
    /// Product display name shown to customers.
    #[serde(default)]
    pub title: String,
    /// Whether customers can transfer their memberships to another user. When `false`, buyers cannot create transfer links. Sellers can still transfer on their behalf.
    #[serde(default)]
    pub transferable: bool,
    /// When the product was last updated, as an ISO 8601 timestamp.
    #[serde(default)]
    pub updated_at: String,
    /// The option set the product's variants span, as a map of attribute name to the values in use, e.g. `{"color": ["Blue", "Red"], "size": ["S", "M", "L"]}`. Derived from the visible, non-invoice variants that carry `attributes`: keys alphabetical, values in the order the variants were created. Read-only. `null` when the product has no variants.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant_attributes: Option<HashMap<String, serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variants: Option<Vec<VariantListItem>>,
    /// Whether the product has been verified by Whop.
    #[serde(default)]
    pub verified: bool,
    /// Whether the product is publicly visible, hidden, or archived.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<String>,
    /// Weight of one item, excluding packaging, in the supplied unit. `null` if no weight is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<ProductWeight>,
}

impl Product {
    pub fn builder() -> ProductBuilder {
        <ProductBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProductBuilder {
    account: Option<HashMap<String, serde_json::Value>>,
    average_review_rating: Option<f64>,
    business_type: Option<String>,
    collect_shipping_address: Option<bool>,
    created_at: Option<String>,
    custom_cta: Option<ProductCustomCta>,
    custom_cta_url: Option<String>,
    custom_statement_descriptor: Option<String>,
    default_variant: Option<ProductPublicVariant>,
    description: Option<String>,
    dimensions: Option<ProductDimensions>,
    experiences: Option<Vec<ProductExperience>>,
    external_identifier: Option<String>,
    faq: Option<Vec<ProductFaq>>,
    gallery_images: Option<Vec<ProductGalleryImage>>,
    global_affiliate_percentage: Option<f64>,
    global_affiliate_status: Option<ProductGlobalAffiliateStatus>,
    headline: Option<String>,
    id: Option<String>,
    industry_type: Option<String>,
    labels: Option<Vec<String>>,
    logo_url: Option<String>,
    marketplace_status: Option<ProductMarketplaceStatus>,
    member_affiliate_percentage: Option<f64>,
    member_affiliate_status: Option<ProductMemberAffiliateStatus>,
    member_count: Option<f64>,
    metadata: Option<HashMap<String, serde_json::Value>>,
    owner_user: Option<HashMap<String, serde_json::Value>>,
    product_page_config: Option<ProductPageConfig>,
    product_tax_code: Option<HashMap<String, serde_json::Value>>,
    published_reviews_count: Option<f64>,
    route: Option<String>,
    tax_category: Option<ProductTaxCategory>,
    tax_category_set_by: Option<ProductTaxCategorySetBy>,
    title: Option<String>,
    transferable: Option<bool>,
    updated_at: Option<String>,
    variant_attributes: Option<HashMap<String, serde_json::Value>>,
    variants: Option<Vec<VariantListItem>>,
    verified: Option<bool>,
    visibility: Option<String>,
    weight: Option<ProductWeight>,
}

impl ProductBuilder {
    pub fn account(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.account = Some(value);
        self
    }

    pub fn average_review_rating(mut self, value: f64) -> Self {
        self.average_review_rating = Some(value);
        self
    }

    pub fn business_type(mut self, value: impl Into<String>) -> Self {
        self.business_type = Some(value.into());
        self
    }

    pub fn collect_shipping_address(mut self, value: bool) -> Self {
        self.collect_shipping_address = Some(value);
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn custom_cta(mut self, value: ProductCustomCta) -> Self {
        self.custom_cta = Some(value);
        self
    }

    pub fn custom_cta_url(mut self, value: impl Into<String>) -> Self {
        self.custom_cta_url = Some(value.into());
        self
    }

    pub fn custom_statement_descriptor(mut self, value: impl Into<String>) -> Self {
        self.custom_statement_descriptor = Some(value.into());
        self
    }

    pub fn default_variant(mut self, value: ProductPublicVariant) -> Self {
        self.default_variant = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn dimensions(mut self, value: ProductDimensions) -> Self {
        self.dimensions = Some(value);
        self
    }

    pub fn experiences(mut self, value: Vec<ProductExperience>) -> Self {
        self.experiences = Some(value);
        self
    }

    pub fn external_identifier(mut self, value: impl Into<String>) -> Self {
        self.external_identifier = Some(value.into());
        self
    }

    pub fn faq(mut self, value: Vec<ProductFaq>) -> Self {
        self.faq = Some(value);
        self
    }

    pub fn gallery_images(mut self, value: Vec<ProductGalleryImage>) -> Self {
        self.gallery_images = Some(value);
        self
    }

    pub fn global_affiliate_percentage(mut self, value: f64) -> Self {
        self.global_affiliate_percentage = Some(value);
        self
    }

    pub fn global_affiliate_status(mut self, value: ProductGlobalAffiliateStatus) -> Self {
        self.global_affiliate_status = Some(value);
        self
    }

    pub fn headline(mut self, value: impl Into<String>) -> Self {
        self.headline = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn industry_type(mut self, value: impl Into<String>) -> Self {
        self.industry_type = Some(value.into());
        self
    }

    pub fn labels(mut self, value: Vec<String>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn logo_url(mut self, value: impl Into<String>) -> Self {
        self.logo_url = Some(value.into());
        self
    }

    pub fn marketplace_status(mut self, value: ProductMarketplaceStatus) -> Self {
        self.marketplace_status = Some(value);
        self
    }

    pub fn member_affiliate_percentage(mut self, value: f64) -> Self {
        self.member_affiliate_percentage = Some(value);
        self
    }

    pub fn member_affiliate_status(mut self, value: ProductMemberAffiliateStatus) -> Self {
        self.member_affiliate_status = Some(value);
        self
    }

    pub fn member_count(mut self, value: f64) -> Self {
        self.member_count = Some(value);
        self
    }

    pub fn metadata(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn owner_user(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.owner_user = Some(value);
        self
    }

    pub fn product_page_config(mut self, value: ProductPageConfig) -> Self {
        self.product_page_config = Some(value);
        self
    }

    pub fn product_tax_code(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.product_tax_code = Some(value);
        self
    }

    pub fn published_reviews_count(mut self, value: f64) -> Self {
        self.published_reviews_count = Some(value);
        self
    }

    pub fn route(mut self, value: impl Into<String>) -> Self {
        self.route = Some(value.into());
        self
    }

    pub fn tax_category(mut self, value: ProductTaxCategory) -> Self {
        self.tax_category = Some(value);
        self
    }

    pub fn tax_category_set_by(mut self, value: ProductTaxCategorySetBy) -> Self {
        self.tax_category_set_by = Some(value);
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

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    pub fn variant_attributes(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.variant_attributes = Some(value);
        self
    }

    pub fn variants(mut self, value: Vec<VariantListItem>) -> Self {
        self.variants = Some(value);
        self
    }

    pub fn verified(mut self, value: bool) -> Self {
        self.verified = Some(value);
        self
    }

    pub fn visibility(mut self, value: impl Into<String>) -> Self {
        self.visibility = Some(value.into());
        self
    }

    pub fn weight(mut self, value: ProductWeight) -> Self {
        self.weight = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Product`].
    /// This method will fail if any of the following fields are not set:
    /// - [`average_review_rating`](ProductBuilder::average_review_rating)
    /// - [`collect_shipping_address`](ProductBuilder::collect_shipping_address)
    /// - [`created_at`](ProductBuilder::created_at)
    /// - [`experiences`](ProductBuilder::experiences)
    /// - [`faq`](ProductBuilder::faq)
    /// - [`gallery_images`](ProductBuilder::gallery_images)
    /// - [`id`](ProductBuilder::id)
    /// - [`labels`](ProductBuilder::labels)
    /// - [`marketplace_status`](ProductBuilder::marketplace_status)
    /// - [`member_count`](ProductBuilder::member_count)
    /// - [`product_page_config`](ProductBuilder::product_page_config)
    /// - [`published_reviews_count`](ProductBuilder::published_reviews_count)
    /// - [`route`](ProductBuilder::route)
    /// - [`title`](ProductBuilder::title)
    /// - [`transferable`](ProductBuilder::transferable)
    /// - [`updated_at`](ProductBuilder::updated_at)
    /// - [`verified`](ProductBuilder::verified)
    pub fn build(self) -> Result<Product, BuildError> {
        Ok(Product {
            account: self.account,
            average_review_rating: self
                .average_review_rating
                .ok_or_else(|| BuildError::missing_field("average_review_rating"))?,
            business_type: self.business_type,
            collect_shipping_address: self
                .collect_shipping_address
                .ok_or_else(|| BuildError::missing_field("collect_shipping_address"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            custom_cta: self.custom_cta,
            custom_cta_url: self.custom_cta_url,
            custom_statement_descriptor: self.custom_statement_descriptor,
            default_variant: self.default_variant,
            description: self.description,
            dimensions: self.dimensions,
            experiences: self
                .experiences
                .ok_or_else(|| BuildError::missing_field("experiences"))?,
            external_identifier: self.external_identifier,
            faq: self.faq.ok_or_else(|| BuildError::missing_field("faq"))?,
            gallery_images: self
                .gallery_images
                .ok_or_else(|| BuildError::missing_field("gallery_images"))?,
            global_affiliate_percentage: self.global_affiliate_percentage,
            global_affiliate_status: self.global_affiliate_status,
            headline: self.headline,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            industry_type: self.industry_type,
            labels: self
                .labels
                .ok_or_else(|| BuildError::missing_field("labels"))?,
            logo_url: self.logo_url,
            marketplace_status: self
                .marketplace_status
                .ok_or_else(|| BuildError::missing_field("marketplace_status"))?,
            member_affiliate_percentage: self.member_affiliate_percentage,
            member_affiliate_status: self.member_affiliate_status,
            member_count: self
                .member_count
                .ok_or_else(|| BuildError::missing_field("member_count"))?,
            metadata: self.metadata,
            owner_user: self.owner_user,
            product_page_config: self
                .product_page_config
                .ok_or_else(|| BuildError::missing_field("product_page_config"))?,
            product_tax_code: self.product_tax_code,
            published_reviews_count: self
                .published_reviews_count
                .ok_or_else(|| BuildError::missing_field("published_reviews_count"))?,
            route: self
                .route
                .ok_or_else(|| BuildError::missing_field("route"))?,
            tax_category: self.tax_category,
            tax_category_set_by: self.tax_category_set_by,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
            transferable: self
                .transferable
                .ok_or_else(|| BuildError::missing_field("transferable"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
            variant_attributes: self.variant_attributes,
            variants: self.variants,
            verified: self
                .verified
                .ok_or_else(|| BuildError::missing_field("verified"))?,
            visibility: self.visibility,
            weight: self.weight,
        })
    }
}
