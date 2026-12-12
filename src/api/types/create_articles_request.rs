pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateArticlesRequest {
    /// Files attached to the article, in display order. Each file must finish its upload first. Replaces the current list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<CreateArticlesRequestAttachmentsItem>>,
    /// Content of the article, in Markdown. Send `null` to remove it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Names of the categories the article belongs to, in display order. Each name has 1 to 64 characters with no leading or trailing spaces, and is matched exactly. Replaces the current list. Send `null` or an empty list to remove all categories.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub categories: Option<Vec<String>>,
    /// Name of the color for the article, for example `blue`. At most 32 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Short summary of the article, at most 1000 characters. Send `null` to remove it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// ID of the experience to add the article to, prefixed `exp_`.
    #[serde(default)]
    pub experience_id: String,
    /// Your own identifier for the article, such as its ID in another system. At most 255 characters, case-sensitive, and unique among the experience's articles. Find the article with `GET /articles?external_id=`. Setting one that another article in the experience has returns a `409`. Send `null` to remove it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Name of the icon for the article, for example `book20`. At most 64 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// HTTP or HTTPS URLs linked to the article, in display order. Each URL has at most 1024 characters. Replaces the current list. Send `null` or an empty list to remove all links.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<String>>,
    /// Image shown for the article. The file must be an image and must finish its upload first. Replaced as a whole. Send `null` to remove it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<CreateArticlesRequestThumbnail>,
    /// Title of the article, at most 255 characters.
    #[serde(default)]
    pub title: String,
}

impl CreateArticlesRequest {
    pub fn builder() -> CreateArticlesRequestBuilder {
        <CreateArticlesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateArticlesRequestBuilder {
    attachments: Option<Vec<CreateArticlesRequestAttachmentsItem>>,
    body: Option<String>,
    categories: Option<Vec<String>>,
    color: Option<String>,
    description: Option<String>,
    experience_id: Option<String>,
    external_id: Option<String>,
    icon: Option<String>,
    links: Option<Vec<String>>,
    thumbnail: Option<CreateArticlesRequestThumbnail>,
    title: Option<String>,
}

impl CreateArticlesRequestBuilder {
    pub fn attachments(mut self, value: Vec<CreateArticlesRequestAttachmentsItem>) -> Self {
        self.attachments = Some(value);
        self
    }

    pub fn body(mut self, value: impl Into<String>) -> Self {
        self.body = Some(value.into());
        self
    }

    pub fn categories(mut self, value: Vec<String>) -> Self {
        self.categories = Some(value);
        self
    }

    pub fn color(mut self, value: impl Into<String>) -> Self {
        self.color = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn experience_id(mut self, value: impl Into<String>) -> Self {
        self.experience_id = Some(value.into());
        self
    }

    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }

    pub fn icon(mut self, value: impl Into<String>) -> Self {
        self.icon = Some(value.into());
        self
    }

    pub fn links(mut self, value: Vec<String>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn thumbnail(mut self, value: CreateArticlesRequestThumbnail) -> Self {
        self.thumbnail = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateArticlesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`experience_id`](CreateArticlesRequestBuilder::experience_id)
    /// - [`title`](CreateArticlesRequestBuilder::title)
    pub fn build(self) -> Result<CreateArticlesRequest, BuildError> {
        Ok(CreateArticlesRequest {
            attachments: self.attachments,
            body: self.body,
            categories: self.categories,
            color: self.color,
            description: self.description,
            experience_id: self
                .experience_id
                .ok_or_else(|| BuildError::missing_field("experience_id"))?,
            external_id: self.external_id,
            icon: self.icon,
            links: self.links,
            thumbnail: self.thumbnail,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
        })
    }
}
