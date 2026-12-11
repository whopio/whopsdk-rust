pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProductFaq {
    /// Answer shown when a buyer opens the question.
    #[serde(default)]
    pub answer: String,
    /// Question ID, prefixed `faq_`.
    #[serde(default)]
    pub id: String,
    /// Question shown on the product page.
    #[serde(default)]
    pub question: String,
}

impl ProductFaq {
    pub fn builder() -> ProductFaqBuilder {
        <ProductFaqBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProductFaqBuilder {
    answer: Option<String>,
    id: Option<String>,
    question: Option<String>,
}

impl ProductFaqBuilder {
    pub fn answer(mut self, value: impl Into<String>) -> Self {
        self.answer = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn question(mut self, value: impl Into<String>) -> Self {
        self.question = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProductFaq`].
    /// This method will fail if any of the following fields are not set:
    /// - [`answer`](ProductFaqBuilder::answer)
    /// - [`id`](ProductFaqBuilder::id)
    /// - [`question`](ProductFaqBuilder::question)
    pub fn build(self) -> Result<ProductFaq, BuildError> {
        Ok(ProductFaq {
            answer: self
                .answer
                .ok_or_else(|| BuildError::missing_field("answer"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            question: self
                .question
                .ok_or_else(|| BuildError::missing_field("question"))?,
        })
    }
}
