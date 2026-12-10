pub use crate::prelude::*;

/// Why the act failed, or the error that the client saw. Send it with the `failure` outcome, or on a `log` event named `error`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EventInputError {
    /// A stable code in snake_case to group errors on, such as `card_declined`.
    #[serde(default)]
    pub code: String,
    /// Whether the code caught the exception.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_handled: Option<bool>,
    /// The message of the exception.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// The stack trace, as the runtime formats it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stack_trace: Option<String>,
    /// The class of the exception, as the runtime names it, such as `TypeError`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

impl EventInputError {
    pub fn builder() -> EventInputErrorBuilder {
        <EventInputErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventInputErrorBuilder {
    code: Option<String>,
    is_handled: Option<bool>,
    message: Option<String>,
    stack_trace: Option<String>,
    r#type: Option<String>,
}

impl EventInputErrorBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn is_handled(mut self, value: bool) -> Self {
        self.is_handled = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn stack_trace(mut self, value: impl Into<String>) -> Self {
        self.stack_trace = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EventInputError`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](EventInputErrorBuilder::code)
    pub fn build(self) -> Result<EventInputError, BuildError> {
        Ok(EventInputError {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            is_handled: self.is_handled,
            message: self.message,
            stack_trace: self.stack_trace,
            r#type: self.r#type,
        })
    }
}
