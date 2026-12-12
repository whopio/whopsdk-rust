pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Article {
    #[serde(default)]
    pub attachments: Vec<File>,
    /// Content of the article, in Markdown. `null` when not set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    /// Name of the color for the article, for example `blue`. `null` when not set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// When the article was created, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// ID of the user who created the article, prefixed `user_`. `null` when an API key created it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by_user_id: Option<String>,
    /// Short summary of the article. `null` when not set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// ID of the experience that holds the article, prefixed `exp_`.
    #[serde(default)]
    pub experience_id: String,
    /// Your own identifier for the article, such as its ID in another system. `null` when not set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Name of the icon for the article, for example `book20`. `null` when not set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Article ID, prefixed `art_`.
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub links: Vec<String>,
    /// Image shown for the article. `null` when not set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<File>,
    /// Title of the article.
    #[serde(default)]
    pub title: String,
    /// When the article was last updated, as an ISO 8601 timestamp.
    #[serde(default)]
    pub updated_at: String,
}

impl Article {
    pub fn builder() -> ArticleBuilder {
        <ArticleBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ArticleBuilder {
    attachments: Option<Vec<File>>,
    body: Option<String>,
    categories: Option<Vec<String>>,
    color: Option<String>,
    created_at: Option<String>,
    created_by_user_id: Option<String>,
    description: Option<String>,
    experience_id: Option<String>,
    external_id: Option<String>,
    icon: Option<String>,
    id: Option<String>,
    links: Option<Vec<String>>,
    thumbnail: Option<File>,
    title: Option<String>,
    updated_at: Option<String>,
}

impl ArticleBuilder {
    pub fn attachments(mut self, value: Vec<File>) -> Self {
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

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn created_by_user_id(mut self, value: impl Into<String>) -> Self {
        self.created_by_user_id = Some(value.into());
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

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn links(mut self, value: Vec<String>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn thumbnail(mut self, value: File) -> Self {
        self.thumbnail = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Article`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attachments`](ArticleBuilder::attachments)
    /// - [`categories`](ArticleBuilder::categories)
    /// - [`created_at`](ArticleBuilder::created_at)
    /// - [`experience_id`](ArticleBuilder::experience_id)
    /// - [`id`](ArticleBuilder::id)
    /// - [`links`](ArticleBuilder::links)
    /// - [`title`](ArticleBuilder::title)
    /// - [`updated_at`](ArticleBuilder::updated_at)
    pub fn build(self) -> Result<Article, BuildError> {
        Ok(Article {
            attachments: self
                .attachments
                .ok_or_else(|| BuildError::missing_field("attachments"))?,
            body: self.body,
            categories: self
                .categories
                .ok_or_else(|| BuildError::missing_field("categories"))?,
            color: self.color,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            created_by_user_id: self.created_by_user_id,
            description: self.description,
            experience_id: self
                .experience_id
                .ok_or_else(|| BuildError::missing_field("experience_id"))?,
            external_id: self.external_id,
            icon: self.icon,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            links: self
                .links
                .ok_or_else(|| BuildError::missing_field("links"))?,
            thumbnail: self.thumbnail,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
        })
    }
}
