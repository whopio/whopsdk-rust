pub use crate::prelude::*;

/// Records the event relates to. Left out when the event has none.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PostEventsCreatedPayloadDataEventsItemRelated {
    /// On `checkout_started`, the cart: one entry per item, shaped like a payment's line items. Amounts are before tax and fees.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_items: Option<Vec<ReceiptLineItem>>,
}

impl PostEventsCreatedPayloadDataEventsItemRelated {
    pub fn builder() -> PostEventsCreatedPayloadDataEventsItemRelatedBuilder {
        <PostEventsCreatedPayloadDataEventsItemRelatedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostEventsCreatedPayloadDataEventsItemRelatedBuilder {
    line_items: Option<Vec<ReceiptLineItem>>,
}

impl PostEventsCreatedPayloadDataEventsItemRelatedBuilder {
    pub fn line_items(mut self, value: Vec<ReceiptLineItem>) -> Self {
        self.line_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostEventsCreatedPayloadDataEventsItemRelated`].
    pub fn build(self) -> Result<PostEventsCreatedPayloadDataEventsItemRelated, BuildError> {
        Ok(PostEventsCreatedPayloadDataEventsItemRelated {
            line_items: self.line_items,
        })
    }
}
