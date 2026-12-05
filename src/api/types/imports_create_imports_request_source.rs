pub use crate::prelude::*;

/// Where to import from. File sources (`jobber`, `housecall_pro`, `servicetitan`, `csv_customers`) take `file_ids`, store sources like `shopify` take `url`, and `stripe` takes neither.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateImportsRequestSource {
    Jobber,
    HousecallPro,
    Servicetitan,
    CsvCustomers,
    Stripe,
    Shopify,
    Woocommerce,
    Gumroad,
    Kajabi,
    Skool,
    Patreon,
    Stan,
    Teachable,
    Squarespace,
    Wix,
    Magento,
    Nas,
    Hotmart,
    StripeLinks,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateImportsRequestSource {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Jobber => serializer.serialize_str("jobber"),
            Self::HousecallPro => serializer.serialize_str("housecall_pro"),
            Self::Servicetitan => serializer.serialize_str("servicetitan"),
            Self::CsvCustomers => serializer.serialize_str("csv_customers"),
            Self::Stripe => serializer.serialize_str("stripe"),
            Self::Shopify => serializer.serialize_str("shopify"),
            Self::Woocommerce => serializer.serialize_str("woocommerce"),
            Self::Gumroad => serializer.serialize_str("gumroad"),
            Self::Kajabi => serializer.serialize_str("kajabi"),
            Self::Skool => serializer.serialize_str("skool"),
            Self::Patreon => serializer.serialize_str("patreon"),
            Self::Stan => serializer.serialize_str("stan"),
            Self::Teachable => serializer.serialize_str("teachable"),
            Self::Squarespace => serializer.serialize_str("squarespace"),
            Self::Wix => serializer.serialize_str("wix"),
            Self::Magento => serializer.serialize_str("magento"),
            Self::Nas => serializer.serialize_str("nas"),
            Self::Hotmart => serializer.serialize_str("hotmart"),
            Self::StripeLinks => serializer.serialize_str("stripe_links"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateImportsRequestSource {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "jobber" => Ok(Self::Jobber),
            "housecall_pro" => Ok(Self::HousecallPro),
            "servicetitan" => Ok(Self::Servicetitan),
            "csv_customers" => Ok(Self::CsvCustomers),
            "stripe" => Ok(Self::Stripe),
            "shopify" => Ok(Self::Shopify),
            "woocommerce" => Ok(Self::Woocommerce),
            "gumroad" => Ok(Self::Gumroad),
            "kajabi" => Ok(Self::Kajabi),
            "skool" => Ok(Self::Skool),
            "patreon" => Ok(Self::Patreon),
            "stan" => Ok(Self::Stan),
            "teachable" => Ok(Self::Teachable),
            "squarespace" => Ok(Self::Squarespace),
            "wix" => Ok(Self::Wix),
            "magento" => Ok(Self::Magento),
            "nas" => Ok(Self::Nas),
            "hotmart" => Ok(Self::Hotmart),
            "stripe_links" => Ok(Self::StripeLinks),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateImportsRequestSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Jobber => write!(f, "jobber"),
            Self::HousecallPro => write!(f, "housecall_pro"),
            Self::Servicetitan => write!(f, "servicetitan"),
            Self::CsvCustomers => write!(f, "csv_customers"),
            Self::Stripe => write!(f, "stripe"),
            Self::Shopify => write!(f, "shopify"),
            Self::Woocommerce => write!(f, "woocommerce"),
            Self::Gumroad => write!(f, "gumroad"),
            Self::Kajabi => write!(f, "kajabi"),
            Self::Skool => write!(f, "skool"),
            Self::Patreon => write!(f, "patreon"),
            Self::Stan => write!(f, "stan"),
            Self::Teachable => write!(f, "teachable"),
            Self::Squarespace => write!(f, "squarespace"),
            Self::Wix => write!(f, "wix"),
            Self::Magento => write!(f, "magento"),
            Self::Nas => write!(f, "nas"),
            Self::Hotmart => write!(f, "hotmart"),
            Self::StripeLinks => write!(f, "stripe_links"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
