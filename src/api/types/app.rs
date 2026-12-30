pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct App {
    /// The account that owns the app.
    #[serde(default)]
    pub account: AccountParent,
    /// Legacy app API key used to authenticate requests on the app's behalf. `null` when no key exists or the caller lacks the `developer:manage_api_key` permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<AppApiKey>,
    /// The `https` address of the script Whop adds to the websites of each business that lets this app add its script, such as `https://cdn.example.com/pixel.js`. `null` if the app adds no script.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_script_url: Option<String>,
    /// Detailed description shown on the app store's in-depth app page, or `null` when none has been set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_store_description: Option<String>,
    /// The type of end-user the app is built for.
    pub app_type: AppAppType,
    /// Average star rating across published reviews for this app, from `1.0` to `5.0`. Returns `0.0` when no published-review rating is available.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub average_review_rating: f64,
    /// Banner image from the app's product listing, or `null` when none is uploaded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner_image: Option<AppBannerImage>,
    /// The production base URL where the app is hosted. `null` if no base URL is configured, if the caller lacks the `developer:basic:read` permission on the app's account, or on list responses, which never expose it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    /// Website businesses created from this app as a template.
    #[serde(default)]
    pub businesses_created_count: i64,
    #[serde(default)]
    pub businesses_created_logo_urls: Vec<String>,
    /// Website businesses created from this app as a template that processed a payment in the last 24 hours. Recounted hourly, so it can be up to an hour behind.
    #[serde(default)]
    pub businesses_with_recent_sales_count: i64,
    /// The app's App Store category, or `null` when none has been set. An app can show a category that `GET /apps/categories` does not list, if it was categorized before the current store categories.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<AppCategory>,
    /// When the app was created, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// The user who owns the publishing account.
    #[serde(default)]
    pub creator: AppCreator,
    /// URL path for the account dashboard view, or `null` when not configured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dashboard_path: Option<String>,
    /// The app's default API key. `null` when the app has no default key or the caller lacks the `developer:manage_api_key` permission; `secret_key` is additionally `null` unless the caller could have created the key themselves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_api_key: Option<AppDefaultApiKey>,
    /// What the app has left to publish, and how a publish in flight is going — `status` is only ever `unpublished`, `publishing`, or `failed` here. `null` means there is nothing to report: the app is fully published, there is no working copy to publish from, or the caller cannot deploy this app. Tell those apart from the app's own `production_web_build`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployment: Option<AppDeployment>,
    /// Short description shown in listings and search results, or `null` if none has been set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// URL path for the discover view, or `null` when not configured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discover_path: Option<String>,
    /// Subdomain identifier for the app's proxied URL, forming https://{domain_id}.apps.whop.com.
    #[serde(default)]
    pub domain_id: String,
    #[serde(default)]
    pub domains: Vec<AppDomain>,
    #[serde(default)]
    pub elements_used: Vec<AppElementsUsedItem>,
    /// URL path for the member-facing hub view, or `null` when not configured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experience_path: Option<String>,
    /// Full URL where the app's hosted web build is served, or `null` if no route is claimed.
    /// DEPRECATED: Read `domains` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hosted_url: Option<String>,
    /// The app's icon. Falls back to the default app icon when none is uploaded.
    #[serde(default)]
    pub icon: AppIcon,
    /// App ID, prefixed `app_`.
    #[serde(default)]
    pub id: String,
    /// The address of the existing website this app was imported from, such as `https://shop.example.com`. `null` if the app was not imported from another site, or if the caller lacks the `developer:basic:read` permission on the app's account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imported_from_url: Option<String>,
    /// Whether the app is published, approved, and visible in the public app store.
    #[serde(default)]
    pub is_app_store_listed: bool,
    /// Whether Whop publishes this app.
    #[serde(default)]
    pub is_whop_app: bool,
    /// The description to show a reader, in the language of the request when Whop has a current translation of `description` in that language. Otherwise the same as `description`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub localized_description: Option<String>,
    /// The name to show a reader, in the language of the request when Whop has a current translation of `name` in that language. Otherwise the same as `name`.
    #[serde(default)]
    pub localized_name: String,
    /// Approval status of the app's product listing on the Whop app store, or `null` when the app has no associated product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marketplace_status: Option<AppMarketplaceStatus>,
    /// The owner's own website that Whop is rebuilding, or rebuilt, as this website for the owner to publish, with how fast each loads. `null` when there is none, once the website has a published build, or when the caller lacks the `developer:manage_builds` permission on the app's account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migrated_from_website: Option<AppMigratedFromWebsite>,
    /// Display name shown on the app store and in experience navigation.
    #[serde(default)]
    pub name: String,
    /// How the app authenticates at the OAuth token endpoint.
    pub oauth_client_type: AppOauthClientType,
    /// URL path to the app's OpenAPI spec file, or `null` when not configured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openapi_path: Option<String>,
    /// Full origin URL of the app's proxied domain, for example https://ab1c2d3e4f.apps.whop.com.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    /// Five-field cron expression, read in UTC, on which Whop runs the production web build's `scheduled()` export once for every installation, with the installation in `ctx.props.app_installation`, no more often than every 15 minutes. Slots are skipped while the app has no production web build with a server entry. `null` when the app has no per-install schedule, or if the caller lacks the `developer:basic:read` permission on the app's account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_install_schedule: Option<String>,
    /// A short-lived signed pass scoping the caller to this app's gated preview hosts — every build preview and the live dev-server sandbox. Add it to a preview host as the `__whop_preview` query param (or `x-whop-preview-token` header). `null` unless the caller is a team member who can read the app's developer settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_token: Option<String>,
    /// Product category a business built from this app as a template sells, such as `pressure_washing`, or `null` when none has been set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_category: Option<String>,
    /// ID of the app's product listing on the Whop app store, or `null` when the app has no associated product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    /// The approved build currently served on Android, or `null` when none is deployed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub production_android_build: Option<AppProductionBuild>,
    /// The approved build currently served on iOS, or `null` when none is deployed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub production_ios_build: Option<AppProductionBuild>,
    /// The approved build currently served on web, or `null` when none is deployed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub production_web_build: Option<AppProductionBuild>,
    /// Published customer reviews for this app.
    #[serde(default)]
    pub published_reviews_count: i64,
    #[serde(default)]
    pub redirect_uris: Vec<String>,
    #[serde(default)]
    pub requested_permissions: Vec<AppRequestedPermission>,
    #[serde(default)]
    pub required_scopes: Vec<AppRequiredScopesItem>,
    /// Claimed subdomain route where hosted web builds are served (`myapp` for myapp.whop.site), or `null` if no route is claimed.
    /// DEPRECATED: Read `domains` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route: Option<String>,
    /// Five-field cron expression, read in UTC, on which Whop runs the production web build's `scheduled()` export once per slot. Slots are skipped while the app has no production web build with a server entry. `null` when the app has no global schedule, or if the caller lacks the `developer:basic:read` permission on the app's account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<String>,
    /// The app's production secrets as an object of string values, injected into the hosted server runtime. `null` when the caller lacks the `developer:update_app` permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secrets: Option<HashMap<String, serde_json::Value>>,
    /// URL path to the app's skills directory, or `null` when not configured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skills_path: Option<String>,
    /// Visibility on the Whop app store: `live` is publicly discoverable, `unlisted` is accessible only via direct link, `hidden` is not visible anywhere.
    pub status: AppStatus,
    /// Whether the app has been verified by Whop and is eligible for the featured apps section.
    #[serde(default)]
    pub verified: bool,
}

impl App {
    pub fn builder() -> AppBuilder {
        <AppBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AppBuilder {
    account: Option<AccountParent>,
    api_key: Option<AppApiKey>,
    app_script_url: Option<String>,
    app_store_description: Option<String>,
    app_type: Option<AppAppType>,
    average_review_rating: Option<f64>,
    banner_image: Option<AppBannerImage>,
    base_url: Option<String>,
    businesses_created_count: Option<i64>,
    businesses_created_logo_urls: Option<Vec<String>>,
    businesses_with_recent_sales_count: Option<i64>,
    category: Option<AppCategory>,
    created_at: Option<String>,
    creator: Option<AppCreator>,
    dashboard_path: Option<String>,
    default_api_key: Option<AppDefaultApiKey>,
    deployment: Option<AppDeployment>,
    description: Option<String>,
    discover_path: Option<String>,
    domain_id: Option<String>,
    domains: Option<Vec<AppDomain>>,
    elements_used: Option<Vec<AppElementsUsedItem>>,
    experience_path: Option<String>,
    hosted_url: Option<String>,
    icon: Option<AppIcon>,
    id: Option<String>,
    imported_from_url: Option<String>,
    is_app_store_listed: Option<bool>,
    is_whop_app: Option<bool>,
    localized_description: Option<String>,
    localized_name: Option<String>,
    marketplace_status: Option<AppMarketplaceStatus>,
    migrated_from_website: Option<AppMigratedFromWebsite>,
    name: Option<String>,
    oauth_client_type: Option<AppOauthClientType>,
    openapi_path: Option<String>,
    origin: Option<String>,
    per_install_schedule: Option<String>,
    preview_token: Option<String>,
    product_category: Option<String>,
    product_id: Option<String>,
    production_android_build: Option<AppProductionBuild>,
    production_ios_build: Option<AppProductionBuild>,
    production_web_build: Option<AppProductionBuild>,
    published_reviews_count: Option<i64>,
    redirect_uris: Option<Vec<String>>,
    requested_permissions: Option<Vec<AppRequestedPermission>>,
    required_scopes: Option<Vec<AppRequiredScopesItem>>,
    route: Option<String>,
    schedule: Option<String>,
    secrets: Option<HashMap<String, serde_json::Value>>,
    skills_path: Option<String>,
    status: Option<AppStatus>,
    verified: Option<bool>,
}

impl AppBuilder {
    pub fn account(mut self, value: AccountParent) -> Self {
        self.account = Some(value);
        self
    }

    pub fn api_key(mut self, value: AppApiKey) -> Self {
        self.api_key = Some(value);
        self
    }

    pub fn app_script_url(mut self, value: impl Into<String>) -> Self {
        self.app_script_url = Some(value.into());
        self
    }

    pub fn app_store_description(mut self, value: impl Into<String>) -> Self {
        self.app_store_description = Some(value.into());
        self
    }

    pub fn app_type(mut self, value: AppAppType) -> Self {
        self.app_type = Some(value);
        self
    }

    pub fn average_review_rating(mut self, value: f64) -> Self {
        self.average_review_rating = Some(value);
        self
    }

    pub fn banner_image(mut self, value: AppBannerImage) -> Self {
        self.banner_image = Some(value);
        self
    }

    pub fn base_url(mut self, value: impl Into<String>) -> Self {
        self.base_url = Some(value.into());
        self
    }

    pub fn businesses_created_count(mut self, value: i64) -> Self {
        self.businesses_created_count = Some(value);
        self
    }

    pub fn businesses_created_logo_urls(mut self, value: Vec<String>) -> Self {
        self.businesses_created_logo_urls = Some(value);
        self
    }

    pub fn businesses_with_recent_sales_count(mut self, value: i64) -> Self {
        self.businesses_with_recent_sales_count = Some(value);
        self
    }

    pub fn category(mut self, value: AppCategory) -> Self {
        self.category = Some(value);
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn creator(mut self, value: AppCreator) -> Self {
        self.creator = Some(value);
        self
    }

    pub fn dashboard_path(mut self, value: impl Into<String>) -> Self {
        self.dashboard_path = Some(value.into());
        self
    }

    pub fn default_api_key(mut self, value: AppDefaultApiKey) -> Self {
        self.default_api_key = Some(value);
        self
    }

    pub fn deployment(mut self, value: AppDeployment) -> Self {
        self.deployment = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn discover_path(mut self, value: impl Into<String>) -> Self {
        self.discover_path = Some(value.into());
        self
    }

    pub fn domain_id(mut self, value: impl Into<String>) -> Self {
        self.domain_id = Some(value.into());
        self
    }

    pub fn domains(mut self, value: Vec<AppDomain>) -> Self {
        self.domains = Some(value);
        self
    }

    pub fn elements_used(mut self, value: Vec<AppElementsUsedItem>) -> Self {
        self.elements_used = Some(value);
        self
    }

    pub fn experience_path(mut self, value: impl Into<String>) -> Self {
        self.experience_path = Some(value.into());
        self
    }

    pub fn hosted_url(mut self, value: impl Into<String>) -> Self {
        self.hosted_url = Some(value.into());
        self
    }

    pub fn icon(mut self, value: AppIcon) -> Self {
        self.icon = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn imported_from_url(mut self, value: impl Into<String>) -> Self {
        self.imported_from_url = Some(value.into());
        self
    }

    pub fn is_app_store_listed(mut self, value: bool) -> Self {
        self.is_app_store_listed = Some(value);
        self
    }

    pub fn is_whop_app(mut self, value: bool) -> Self {
        self.is_whop_app = Some(value);
        self
    }

    pub fn localized_description(mut self, value: impl Into<String>) -> Self {
        self.localized_description = Some(value.into());
        self
    }

    pub fn localized_name(mut self, value: impl Into<String>) -> Self {
        self.localized_name = Some(value.into());
        self
    }

    pub fn marketplace_status(mut self, value: AppMarketplaceStatus) -> Self {
        self.marketplace_status = Some(value);
        self
    }

    pub fn migrated_from_website(mut self, value: AppMigratedFromWebsite) -> Self {
        self.migrated_from_website = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn oauth_client_type(mut self, value: AppOauthClientType) -> Self {
        self.oauth_client_type = Some(value);
        self
    }

    pub fn openapi_path(mut self, value: impl Into<String>) -> Self {
        self.openapi_path = Some(value.into());
        self
    }

    pub fn origin(mut self, value: impl Into<String>) -> Self {
        self.origin = Some(value.into());
        self
    }

    pub fn per_install_schedule(mut self, value: impl Into<String>) -> Self {
        self.per_install_schedule = Some(value.into());
        self
    }

    pub fn preview_token(mut self, value: impl Into<String>) -> Self {
        self.preview_token = Some(value.into());
        self
    }

    pub fn product_category(mut self, value: impl Into<String>) -> Self {
        self.product_category = Some(value.into());
        self
    }

    pub fn product_id(mut self, value: impl Into<String>) -> Self {
        self.product_id = Some(value.into());
        self
    }

    pub fn production_android_build(mut self, value: AppProductionBuild) -> Self {
        self.production_android_build = Some(value);
        self
    }

    pub fn production_ios_build(mut self, value: AppProductionBuild) -> Self {
        self.production_ios_build = Some(value);
        self
    }

    pub fn production_web_build(mut self, value: AppProductionBuild) -> Self {
        self.production_web_build = Some(value);
        self
    }

    pub fn published_reviews_count(mut self, value: i64) -> Self {
        self.published_reviews_count = Some(value);
        self
    }

    pub fn redirect_uris(mut self, value: Vec<String>) -> Self {
        self.redirect_uris = Some(value);
        self
    }

    pub fn requested_permissions(mut self, value: Vec<AppRequestedPermission>) -> Self {
        self.requested_permissions = Some(value);
        self
    }

    pub fn required_scopes(mut self, value: Vec<AppRequiredScopesItem>) -> Self {
        self.required_scopes = Some(value);
        self
    }

    pub fn route(mut self, value: impl Into<String>) -> Self {
        self.route = Some(value.into());
        self
    }

    pub fn schedule(mut self, value: impl Into<String>) -> Self {
        self.schedule = Some(value.into());
        self
    }

    pub fn secrets(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.secrets = Some(value);
        self
    }

    pub fn skills_path(mut self, value: impl Into<String>) -> Self {
        self.skills_path = Some(value.into());
        self
    }

    pub fn status(mut self, value: AppStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn verified(mut self, value: bool) -> Self {
        self.verified = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`App`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account`](AppBuilder::account)
    /// - [`app_type`](AppBuilder::app_type)
    /// - [`average_review_rating`](AppBuilder::average_review_rating)
    /// - [`businesses_created_count`](AppBuilder::businesses_created_count)
    /// - [`businesses_created_logo_urls`](AppBuilder::businesses_created_logo_urls)
    /// - [`businesses_with_recent_sales_count`](AppBuilder::businesses_with_recent_sales_count)
    /// - [`created_at`](AppBuilder::created_at)
    /// - [`creator`](AppBuilder::creator)
    /// - [`domain_id`](AppBuilder::domain_id)
    /// - [`domains`](AppBuilder::domains)
    /// - [`elements_used`](AppBuilder::elements_used)
    /// - [`icon`](AppBuilder::icon)
    /// - [`id`](AppBuilder::id)
    /// - [`is_app_store_listed`](AppBuilder::is_app_store_listed)
    /// - [`is_whop_app`](AppBuilder::is_whop_app)
    /// - [`localized_name`](AppBuilder::localized_name)
    /// - [`name`](AppBuilder::name)
    /// - [`oauth_client_type`](AppBuilder::oauth_client_type)
    /// - [`published_reviews_count`](AppBuilder::published_reviews_count)
    /// - [`redirect_uris`](AppBuilder::redirect_uris)
    /// - [`requested_permissions`](AppBuilder::requested_permissions)
    /// - [`required_scopes`](AppBuilder::required_scopes)
    /// - [`status`](AppBuilder::status)
    /// - [`verified`](AppBuilder::verified)
    pub fn build(self) -> Result<App, BuildError> {
        Ok(App {
            account: self
                .account
                .ok_or_else(|| BuildError::missing_field("account"))?,
            api_key: self.api_key,
            app_script_url: self.app_script_url,
            app_store_description: self.app_store_description,
            app_type: self
                .app_type
                .ok_or_else(|| BuildError::missing_field("app_type"))?,
            average_review_rating: self
                .average_review_rating
                .ok_or_else(|| BuildError::missing_field("average_review_rating"))?,
            banner_image: self.banner_image,
            base_url: self.base_url,
            businesses_created_count: self
                .businesses_created_count
                .ok_or_else(|| BuildError::missing_field("businesses_created_count"))?,
            businesses_created_logo_urls: self
                .businesses_created_logo_urls
                .ok_or_else(|| BuildError::missing_field("businesses_created_logo_urls"))?,
            businesses_with_recent_sales_count: self
                .businesses_with_recent_sales_count
                .ok_or_else(|| BuildError::missing_field("businesses_with_recent_sales_count"))?,
            category: self.category,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            creator: self
                .creator
                .ok_or_else(|| BuildError::missing_field("creator"))?,
            dashboard_path: self.dashboard_path,
            default_api_key: self.default_api_key,
            deployment: self.deployment,
            description: self.description,
            discover_path: self.discover_path,
            domain_id: self
                .domain_id
                .ok_or_else(|| BuildError::missing_field("domain_id"))?,
            domains: self
                .domains
                .ok_or_else(|| BuildError::missing_field("domains"))?,
            elements_used: self
                .elements_used
                .ok_or_else(|| BuildError::missing_field("elements_used"))?,
            experience_path: self.experience_path,
            hosted_url: self.hosted_url,
            icon: self.icon.ok_or_else(|| BuildError::missing_field("icon"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            imported_from_url: self.imported_from_url,
            is_app_store_listed: self
                .is_app_store_listed
                .ok_or_else(|| BuildError::missing_field("is_app_store_listed"))?,
            is_whop_app: self
                .is_whop_app
                .ok_or_else(|| BuildError::missing_field("is_whop_app"))?,
            localized_description: self.localized_description,
            localized_name: self
                .localized_name
                .ok_or_else(|| BuildError::missing_field("localized_name"))?,
            marketplace_status: self.marketplace_status,
            migrated_from_website: self.migrated_from_website,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            oauth_client_type: self
                .oauth_client_type
                .ok_or_else(|| BuildError::missing_field("oauth_client_type"))?,
            openapi_path: self.openapi_path,
            origin: self.origin,
            per_install_schedule: self.per_install_schedule,
            preview_token: self.preview_token,
            product_category: self.product_category,
            product_id: self.product_id,
            production_android_build: self.production_android_build,
            production_ios_build: self.production_ios_build,
            production_web_build: self.production_web_build,
            published_reviews_count: self
                .published_reviews_count
                .ok_or_else(|| BuildError::missing_field("published_reviews_count"))?,
            redirect_uris: self
                .redirect_uris
                .ok_or_else(|| BuildError::missing_field("redirect_uris"))?,
            requested_permissions: self
                .requested_permissions
                .ok_or_else(|| BuildError::missing_field("requested_permissions"))?,
            required_scopes: self
                .required_scopes
                .ok_or_else(|| BuildError::missing_field("required_scopes"))?,
            route: self.route,
            schedule: self.schedule,
            secrets: self.secrets,
            skills_path: self.skills_path,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            verified: self
                .verified
                .ok_or_else(|| BuildError::missing_field("verified"))?,
        })
    }
}
