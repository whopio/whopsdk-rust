pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ExternalMessageEmail {
    /// The address the email was sent from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_address: Option<String>,
    /// The email's ID, prefixed `emsg_`.
    #[serde(default)]
    pub id: String,
    /// Always `email_message`.
    pub object: ExternalMessageEmailObject,
    /// The delivery status for this email.
    pub status: ExternalMessageEmailStatus,
    /// The email's subject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// The address of the recipient this message is for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_address: Option<String>,
}

impl ExternalMessageEmail {
    pub fn builder() -> ExternalMessageEmailBuilder {
        <ExternalMessageEmailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExternalMessageEmailBuilder {
    from_address: Option<String>,
    id: Option<String>,
    object: Option<ExternalMessageEmailObject>,
    status: Option<ExternalMessageEmailStatus>,
    subject: Option<String>,
    to_address: Option<String>,
}

impl ExternalMessageEmailBuilder {
    pub fn from_address(mut self, value: impl Into<String>) -> Self {
        self.from_address = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn object(mut self, value: ExternalMessageEmailObject) -> Self {
        self.object = Some(value);
        self
    }

    pub fn status(mut self, value: ExternalMessageEmailStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn subject(mut self, value: impl Into<String>) -> Self {
        self.subject = Some(value.into());
        self
    }

    pub fn to_address(mut self, value: impl Into<String>) -> Self {
        self.to_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ExternalMessageEmail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](ExternalMessageEmailBuilder::id)
    /// - [`object`](ExternalMessageEmailBuilder::object)
    /// - [`status`](ExternalMessageEmailBuilder::status)
    pub fn build(self) -> Result<ExternalMessageEmail, BuildError> {
        Ok(ExternalMessageEmail {
            from_address: self.from_address,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            object: self
                .object
                .ok_or_else(|| BuildError::missing_field("object"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            subject: self.subject,
            to_address: self.to_address,
        })
    }
}
