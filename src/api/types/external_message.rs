pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "object")]
#[non_exhaustive]
pub enum ExternalMessage {
    #[serde(rename = "email_message")]
    #[non_exhaustive]
    EmailMessage {
        #[serde(skip_serializing_if = "Option::is_none")]
        clicked_at: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        from_address: Option<String>,
        #[serde(default)]
        id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        opened_at: Option<String>,
        status: ExternalMessageEmailStatus,
        #[serde(skip_serializing_if = "Option::is_none")]
        subject: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        to_address: Option<String>,
    },

    #[serde(rename = "handwritten_card")]
    #[non_exhaustive]
    HandwrittenCard {
        #[serde(default)]
        id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        mailed_at: Option<String>,
        #[serde(default)]
        mailing_address_id: String,
        status: ExternalMessageHandwrittenCardStatus,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl ExternalMessage {
    pub fn email_message(id: String, status: ExternalMessageEmailStatus) -> Self {
        Self::EmailMessage {
            clicked_at: None,
            from_address: None,
            id,
            opened_at: None,
            status,
            subject: None,
            to_address: None,
        }
    }

    pub fn handwritten_card(
        id: String,
        mailing_address_id: String,
        status: ExternalMessageHandwrittenCardStatus,
    ) -> Self {
        Self::HandwrittenCard {
            id,
            mailed_at: None,
            mailing_address_id,
            status,
        }
    }

    pub fn email_message_with_clicked_at(
        clicked_at: String,
        from_address: Option<String>,
        id: String,
        opened_at: Option<String>,
        status: ExternalMessageEmailStatus,
        subject: Option<String>,
        to_address: Option<String>,
    ) -> Self {
        Self::EmailMessage {
            clicked_at: Some(clicked_at),
            from_address,
            id,
            opened_at,
            status,
            subject,
            to_address,
        }
    }

    pub fn email_message_with_from_address(
        clicked_at: Option<String>,
        from_address: String,
        id: String,
        opened_at: Option<String>,
        status: ExternalMessageEmailStatus,
        subject: Option<String>,
        to_address: Option<String>,
    ) -> Self {
        Self::EmailMessage {
            clicked_at,
            from_address: Some(from_address),
            id,
            opened_at,
            status,
            subject,
            to_address,
        }
    }

    pub fn email_message_with_opened_at(
        clicked_at: Option<String>,
        from_address: Option<String>,
        id: String,
        opened_at: String,
        status: ExternalMessageEmailStatus,
        subject: Option<String>,
        to_address: Option<String>,
    ) -> Self {
        Self::EmailMessage {
            clicked_at,
            from_address,
            id,
            opened_at: Some(opened_at),
            status,
            subject,
            to_address,
        }
    }

    pub fn email_message_with_subject(
        clicked_at: Option<String>,
        from_address: Option<String>,
        id: String,
        opened_at: Option<String>,
        status: ExternalMessageEmailStatus,
        subject: String,
        to_address: Option<String>,
    ) -> Self {
        Self::EmailMessage {
            clicked_at,
            from_address,
            id,
            opened_at,
            status,
            subject: Some(subject),
            to_address,
        }
    }

    pub fn email_message_with_to_address(
        clicked_at: Option<String>,
        from_address: Option<String>,
        id: String,
        opened_at: Option<String>,
        status: ExternalMessageEmailStatus,
        subject: Option<String>,
        to_address: String,
    ) -> Self {
        Self::EmailMessage {
            clicked_at,
            from_address,
            id,
            opened_at,
            status,
            subject,
            to_address: Some(to_address),
        }
    }

    pub fn handwritten_card_with_mailed_at(
        id: String,
        mailed_at: String,
        mailing_address_id: String,
        status: ExternalMessageHandwrittenCardStatus,
    ) -> Self {
        Self::HandwrittenCard {
            id,
            mailed_at: Some(mailed_at),
            mailing_address_id,
            status,
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
