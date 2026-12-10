pub use crate::prelude::*;

/// The page on the web, or the screen in an app. Sizes are in logical pixels.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EventInputPage {
    /// The height of all the content, including the part outside the visible window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_height: Option<i64>,
    /// The width of all the content, including the part outside the visible window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_width: Option<i64>,
    /// The URL of the previous page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referrer_url: Option<String>,
    /// The title of the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The full URL of the page, with the query string. Whop reads UTM parameters and ad click IDs from it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The route template of the page, with parameters in place of IDs, such as `/products/:id`. In an app, the name of the screen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_template: Option<String>,
    /// The height of the visible part of the window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewport_height: Option<i64>,
    /// The width of the visible part of the window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewport_width: Option<i64>,
}

impl EventInputPage {
    pub fn builder() -> EventInputPageBuilder {
        <EventInputPageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventInputPageBuilder {
    content_height: Option<i64>,
    content_width: Option<i64>,
    referrer_url: Option<String>,
    title: Option<String>,
    url: Option<String>,
    url_template: Option<String>,
    viewport_height: Option<i64>,
    viewport_width: Option<i64>,
}

impl EventInputPageBuilder {
    pub fn content_height(mut self, value: i64) -> Self {
        self.content_height = Some(value);
        self
    }

    pub fn content_width(mut self, value: i64) -> Self {
        self.content_width = Some(value);
        self
    }

    pub fn referrer_url(mut self, value: impl Into<String>) -> Self {
        self.referrer_url = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn url_template(mut self, value: impl Into<String>) -> Self {
        self.url_template = Some(value.into());
        self
    }

    pub fn viewport_height(mut self, value: i64) -> Self {
        self.viewport_height = Some(value);
        self
    }

    pub fn viewport_width(mut self, value: i64) -> Self {
        self.viewport_width = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EventInputPage`].
    pub fn build(self) -> Result<EventInputPage, BuildError> {
        Ok(EventInputPage {
            content_height: self.content_height,
            content_width: self.content_width,
            referrer_url: self.referrer_url,
            title: self.title,
            url: self.url,
            url_template: self.url_template,
            viewport_height: self.viewport_height,
            viewport_width: self.viewport_width,
        })
    }
}
