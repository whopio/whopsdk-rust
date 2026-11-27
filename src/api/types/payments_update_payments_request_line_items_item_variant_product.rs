pub use crate::prelude::*;

/// Product for the line, matched by `external_identifier`. Created hidden if it doesn't exist. An existing product must be hidden.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdatePaymentsRequestLineItemsItemVariantProduct {
    /// Your identifier for the product.
    #[serde(default)]
    pub external_identifier: String,
    /// Product name, shown as the line's label on the receipt.
    #[serde(default)]
    pub title: String,
}

impl UpdatePaymentsRequestLineItemsItemVariantProduct {
    pub fn builder() -> UpdatePaymentsRequestLineItemsItemVariantProductBuilder {
        <UpdatePaymentsRequestLineItemsItemVariantProductBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePaymentsRequestLineItemsItemVariantProductBuilder {
    external_identifier: Option<String>,
    title: Option<String>,
}

impl UpdatePaymentsRequestLineItemsItemVariantProductBuilder {
    pub fn external_identifier(mut self, value: impl Into<String>) -> Self {
        self.external_identifier = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdatePaymentsRequestLineItemsItemVariantProduct`].
    /// This method will fail if any of the following fields are not set:
    /// - [`external_identifier`](UpdatePaymentsRequestLineItemsItemVariantProductBuilder::external_identifier)
    /// - [`title`](UpdatePaymentsRequestLineItemsItemVariantProductBuilder::title)
    pub fn build(self) -> Result<UpdatePaymentsRequestLineItemsItemVariantProduct, BuildError> {
        Ok(UpdatePaymentsRequestLineItemsItemVariantProduct {
            external_identifier: self
                .external_identifier
                .ok_or_else(|| BuildError::missing_field("external_identifier"))?,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
        })
    }
}
