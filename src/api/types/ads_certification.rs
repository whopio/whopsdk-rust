pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AdsCertification {
    /// The business name on the certification.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_name: Option<String>,
    /// The kind of certified business.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_type: Option<AdsCertificationBusinessType>,
    /// The certification, such as `prescription_drug_ads` for a LegitScript certification.
    pub certification_type: AdsCertificationCertificationType,
    #[serde(default)]
    pub countries: Vec<String>,
    /// The LegitScript-certified website. Every ad on the account links to this domain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl AdsCertification {
    pub fn builder() -> AdsCertificationBuilder {
        <AdsCertificationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdsCertificationBuilder {
    business_name: Option<String>,
    business_type: Option<AdsCertificationBusinessType>,
    certification_type: Option<AdsCertificationCertificationType>,
    countries: Option<Vec<String>>,
    url: Option<String>,
}

impl AdsCertificationBuilder {
    pub fn business_name(mut self, value: impl Into<String>) -> Self {
        self.business_name = Some(value.into());
        self
    }

    pub fn business_type(mut self, value: AdsCertificationBusinessType) -> Self {
        self.business_type = Some(value);
        self
    }

    pub fn certification_type(mut self, value: AdsCertificationCertificationType) -> Self {
        self.certification_type = Some(value);
        self
    }

    pub fn countries(mut self, value: Vec<String>) -> Self {
        self.countries = Some(value);
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AdsCertification`].
    /// This method will fail if any of the following fields are not set:
    /// - [`certification_type`](AdsCertificationBuilder::certification_type)
    /// - [`countries`](AdsCertificationBuilder::countries)
    pub fn build(self) -> Result<AdsCertification, BuildError> {
        Ok(AdsCertification {
            business_name: self.business_name,
            business_type: self.business_type,
            certification_type: self
                .certification_type
                .ok_or_else(|| BuildError::missing_field("certification_type"))?,
            countries: self
                .countries
                .ok_or_else(|| BuildError::missing_field("countries"))?,
            url: self.url,
        })
    }
}
