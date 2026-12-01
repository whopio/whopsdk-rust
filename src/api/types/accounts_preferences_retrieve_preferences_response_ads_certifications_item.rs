pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RetrievePreferencesResponseAdsCertificationsItem {
    /// The business name on the latest application.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_name: Option<String>,
    /// The kind of business on the latest application. `null` until the account applies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_type: Option<RetrievePreferencesResponseAdsCertificationsItemBusinessType>,
    /// The certification this entry describes.
    pub certification_type: RetrievePreferencesResponseAdsCertificationsItemCertificationType,
    /// Countries the latest application covers, as ISO 3166-1 alpha-2 codes.
    #[serde(default)]
    pub countries: Vec<String>,
    /// Why the latest application was denied. `null` unless `status` is `denied`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub denial_reason: Option<String>,
    /// The latest application's request ID, prefixed `inrq_`. `null` until the account applies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// `not_started` until the account applies, `pending_information` while an application waits for answers, and `approved` once every field is answered. `denied` appears only on applications Whop closed.
    pub status: RetrievePreferencesResponseAdsCertificationsItemStatus,
    /// The LegitScript-certified website on the latest application. While the certification is approved, every ad on the account must link to this domain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl RetrievePreferencesResponseAdsCertificationsItem {
    pub fn builder() -> RetrievePreferencesResponseAdsCertificationsItemBuilder {
        <RetrievePreferencesResponseAdsCertificationsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrievePreferencesResponseAdsCertificationsItemBuilder {
    business_name: Option<String>,
    business_type: Option<RetrievePreferencesResponseAdsCertificationsItemBusinessType>,
    certification_type: Option<RetrievePreferencesResponseAdsCertificationsItemCertificationType>,
    countries: Option<Vec<String>>,
    denial_reason: Option<String>,
    request_id: Option<String>,
    status: Option<RetrievePreferencesResponseAdsCertificationsItemStatus>,
    url: Option<String>,
}

impl RetrievePreferencesResponseAdsCertificationsItemBuilder {
    pub fn business_name(mut self, value: impl Into<String>) -> Self {
        self.business_name = Some(value.into());
        self
    }

    pub fn business_type(
        mut self,
        value: RetrievePreferencesResponseAdsCertificationsItemBusinessType,
    ) -> Self {
        self.business_type = Some(value);
        self
    }

    pub fn certification_type(
        mut self,
        value: RetrievePreferencesResponseAdsCertificationsItemCertificationType,
    ) -> Self {
        self.certification_type = Some(value);
        self
    }

    pub fn countries(mut self, value: Vec<String>) -> Self {
        self.countries = Some(value);
        self
    }

    pub fn denial_reason(mut self, value: impl Into<String>) -> Self {
        self.denial_reason = Some(value.into());
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn status(mut self, value: RetrievePreferencesResponseAdsCertificationsItemStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RetrievePreferencesResponseAdsCertificationsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`certification_type`](RetrievePreferencesResponseAdsCertificationsItemBuilder::certification_type)
    /// - [`countries`](RetrievePreferencesResponseAdsCertificationsItemBuilder::countries)
    /// - [`status`](RetrievePreferencesResponseAdsCertificationsItemBuilder::status)
    pub fn build(self) -> Result<RetrievePreferencesResponseAdsCertificationsItem, BuildError> {
        Ok(RetrievePreferencesResponseAdsCertificationsItem {
            business_name: self.business_name,
            business_type: self.business_type,
            certification_type: self
                .certification_type
                .ok_or_else(|| BuildError::missing_field("certification_type"))?,
            countries: self
                .countries
                .ok_or_else(|| BuildError::missing_field("countries"))?,
            denial_reason: self.denial_reason,
            request_id: self.request_id,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            url: self.url,
        })
    }
}
