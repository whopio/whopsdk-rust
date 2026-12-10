pub use crate::prelude::*;

/// The element of an `impression` or a `click`. Positions and sizes are in logical pixels from the top-left corner of the page content.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EventInputTargetElement {
    /// The height of the element.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// Whether the element or one of its parents takes clicks. A click on an element that does not take clicks is a dead click.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_interactive: Option<bool>,
    /// The key that you set on the element.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The zero-based position of the element in its list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_index: Option<i64>,
    /// The horizontal position where the pointer or the finger hit, on a `click`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pointer_x: Option<i64>,
    /// The vertical position where the pointer or the finger hit, on a `click`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pointer_y: Option<i64>,
    /// The `role` attribute of the element, or its accessibility trait in an app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// The HTML tag name, such as `button`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// The destination of a link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The width of the element.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// The horizontal position of the element.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<i64>,
    /// The vertical position of the element.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<i64>,
}

impl EventInputTargetElement {
    pub fn builder() -> EventInputTargetElementBuilder {
        <EventInputTargetElementBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventInputTargetElementBuilder {
    height: Option<i64>,
    is_interactive: Option<bool>,
    key: Option<String>,
    list_index: Option<i64>,
    pointer_x: Option<i64>,
    pointer_y: Option<i64>,
    role: Option<String>,
    tag: Option<String>,
    url: Option<String>,
    width: Option<i64>,
    x: Option<i64>,
    y: Option<i64>,
}

impl EventInputTargetElementBuilder {
    pub fn height(mut self, value: i64) -> Self {
        self.height = Some(value);
        self
    }

    pub fn is_interactive(mut self, value: bool) -> Self {
        self.is_interactive = Some(value);
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn list_index(mut self, value: i64) -> Self {
        self.list_index = Some(value);
        self
    }

    pub fn pointer_x(mut self, value: i64) -> Self {
        self.pointer_x = Some(value);
        self
    }

    pub fn pointer_y(mut self, value: i64) -> Self {
        self.pointer_y = Some(value);
        self
    }

    pub fn role(mut self, value: impl Into<String>) -> Self {
        self.role = Some(value.into());
        self
    }

    pub fn tag(mut self, value: impl Into<String>) -> Self {
        self.tag = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn width(mut self, value: i64) -> Self {
        self.width = Some(value);
        self
    }

    pub fn x(mut self, value: i64) -> Self {
        self.x = Some(value);
        self
    }

    pub fn y(mut self, value: i64) -> Self {
        self.y = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EventInputTargetElement`].
    pub fn build(self) -> Result<EventInputTargetElement, BuildError> {
        Ok(EventInputTargetElement {
            height: self.height,
            is_interactive: self.is_interactive,
            key: self.key,
            list_index: self.list_index,
            pointer_x: self.pointer_x,
            pointer_y: self.pointer_y,
            role: self.role,
            tag: self.tag,
            url: self.url,
            width: self.width,
            x: self.x,
            y: self.y,
        })
    }
}
