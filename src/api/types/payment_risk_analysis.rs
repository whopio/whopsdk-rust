pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PaymentRiskAnalysis {
    /// Share of this buyer's charge attempts at this account that succeeded, from 0 to 100. An attempt is a payment at this account whose status is succeeded or failed. Null when this buyer has no such attempt here. Payments at other accounts are not included.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub authorization_rate: Option<f64>,
    /// True when the billing address country and the checkout IP country are the same. Null when either country is unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_country_matches_ip: Option<bool>,
    /// IP address Whop captured from the buyer's browser at checkout. Null when the buyer was not present, or when the merchant's server supplied the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// City derived from the checkout IP. Null when it was not resolved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_city: Option<String>,
    /// Country derived from the checkout IP, as an ISO 3166-1 alpha-2 code. Null when it was not resolved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_country: Option<String>,
    /// Latitude of the checkout IP. Taken from the edge capture when it has one, otherwise from the local IP geolocation file for this browser IP. Null when neither has coordinates.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub ip_latitude: Option<f64>,
    /// Longitude of the checkout IP. Taken from the edge capture when it has one, otherwise from the local IP geolocation file for this browser IP. Null when neither has coordinates.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub ip_longitude: Option<f64>,
    /// Region or state derived from the checkout IP. Null when it was not resolved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_region: Option<String>,
    /// How closely this buyer's name matches the local part of their email, from 0 to 1. 1 means the letters and digits are the same string, using edit distance. Computed only from this payment. Null when the payment has no name or no email.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub name_email_similarity: Option<f64>,
    /// How many other buyers at this account paid with the same card as this payment. Capped at 100, which means 100 or more. Buyers at other accounts are not included.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub related_customers_count: Option<i64>,
    /// How many other payments at this account share this customer account or card. Capped at 100, which means 100 or more. Payments at other accounts are not included.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub related_payments_count: Option<i64>,
    /// True when the shipping address country and the checkout IP country are the same. Null when the payment has no shipping address, or when either country is unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_country_matches_ip: Option<bool>,
}

impl PaymentRiskAnalysis {
    pub fn builder() -> PaymentRiskAnalysisBuilder {
        <PaymentRiskAnalysisBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentRiskAnalysisBuilder {
    authorization_rate: Option<f64>,
    billing_country_matches_ip: Option<bool>,
    ip_address: Option<String>,
    ip_city: Option<String>,
    ip_country: Option<String>,
    ip_latitude: Option<f64>,
    ip_longitude: Option<f64>,
    ip_region: Option<String>,
    name_email_similarity: Option<f64>,
    related_customers_count: Option<i64>,
    related_payments_count: Option<i64>,
    shipping_country_matches_ip: Option<bool>,
}

impl PaymentRiskAnalysisBuilder {
    pub fn authorization_rate(mut self, value: f64) -> Self {
        self.authorization_rate = Some(value);
        self
    }

    pub fn billing_country_matches_ip(mut self, value: bool) -> Self {
        self.billing_country_matches_ip = Some(value);
        self
    }

    pub fn ip_address(mut self, value: impl Into<String>) -> Self {
        self.ip_address = Some(value.into());
        self
    }

    pub fn ip_city(mut self, value: impl Into<String>) -> Self {
        self.ip_city = Some(value.into());
        self
    }

    pub fn ip_country(mut self, value: impl Into<String>) -> Self {
        self.ip_country = Some(value.into());
        self
    }

    pub fn ip_latitude(mut self, value: f64) -> Self {
        self.ip_latitude = Some(value);
        self
    }

    pub fn ip_longitude(mut self, value: f64) -> Self {
        self.ip_longitude = Some(value);
        self
    }

    pub fn ip_region(mut self, value: impl Into<String>) -> Self {
        self.ip_region = Some(value.into());
        self
    }

    pub fn name_email_similarity(mut self, value: f64) -> Self {
        self.name_email_similarity = Some(value);
        self
    }

    pub fn related_customers_count(mut self, value: i64) -> Self {
        self.related_customers_count = Some(value);
        self
    }

    pub fn related_payments_count(mut self, value: i64) -> Self {
        self.related_payments_count = Some(value);
        self
    }

    pub fn shipping_country_matches_ip(mut self, value: bool) -> Self {
        self.shipping_country_matches_ip = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PaymentRiskAnalysis`].
    pub fn build(self) -> Result<PaymentRiskAnalysis, BuildError> {
        Ok(PaymentRiskAnalysis {
            authorization_rate: self.authorization_rate,
            billing_country_matches_ip: self.billing_country_matches_ip,
            ip_address: self.ip_address,
            ip_city: self.ip_city,
            ip_country: self.ip_country,
            ip_latitude: self.ip_latitude,
            ip_longitude: self.ip_longitude,
            ip_region: self.ip_region,
            name_email_similarity: self.name_email_similarity,
            related_customers_count: self.related_customers_count,
            related_payments_count: self.related_payments_count,
            shipping_country_matches_ip: self.shipping_country_matches_ip,
        })
    }
}
