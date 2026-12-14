pub use crate::prelude::*;

/// Checkout appearance over the variant's and account's: hex colors, a font key and a corner shape.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateCheckoutConfigurationsRequestCheckoutStyling {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_style: Option<CreateCheckoutConfigurationsRequestCheckoutStylingBorderStyle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button_color: Option<String>,
    /// One of `system`, `roboto`, `open_sans`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_family: Option<String>,
}

impl CreateCheckoutConfigurationsRequestCheckoutStyling {
    pub fn builder() -> CreateCheckoutConfigurationsRequestCheckoutStylingBuilder {
        <CreateCheckoutConfigurationsRequestCheckoutStylingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCheckoutConfigurationsRequestCheckoutStylingBuilder {
    background_color: Option<String>,
    border_style: Option<CreateCheckoutConfigurationsRequestCheckoutStylingBorderStyle>,
    button_color: Option<String>,
    font_family: Option<String>,
}

impl CreateCheckoutConfigurationsRequestCheckoutStylingBuilder {
    pub fn background_color(mut self, value: impl Into<String>) -> Self {
        self.background_color = Some(value.into());
        self
    }

    pub fn border_style(
        mut self,
        value: CreateCheckoutConfigurationsRequestCheckoutStylingBorderStyle,
    ) -> Self {
        self.border_style = Some(value);
        self
    }

    pub fn button_color(mut self, value: impl Into<String>) -> Self {
        self.button_color = Some(value.into());
        self
    }

    pub fn font_family(mut self, value: impl Into<String>) -> Self {
        self.font_family = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateCheckoutConfigurationsRequestCheckoutStyling`].
    pub fn build(self) -> Result<CreateCheckoutConfigurationsRequestCheckoutStyling, BuildError> {
        Ok(CreateCheckoutConfigurationsRequestCheckoutStyling {
            background_color: self.background_color,
            border_style: self.border_style,
            button_color: self.button_color,
            font_family: self.font_family,
        })
    }
}
