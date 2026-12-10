pub use crate::prelude::*;

/// Button on the ad.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RecommendedActionAdVideoPreviewCallToAction {
    ShopNow,
    LearnMore,
    SignUp,
    Subscribe,
    GetOffer,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for RecommendedActionAdVideoPreviewCallToAction {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::ShopNow => serializer.serialize_str("shop_now"),
            Self::LearnMore => serializer.serialize_str("learn_more"),
            Self::SignUp => serializer.serialize_str("sign_up"),
            Self::Subscribe => serializer.serialize_str("subscribe"),
            Self::GetOffer => serializer.serialize_str("get_offer"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for RecommendedActionAdVideoPreviewCallToAction {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "shop_now" => Ok(Self::ShopNow),
            "learn_more" => Ok(Self::LearnMore),
            "sign_up" => Ok(Self::SignUp),
            "subscribe" => Ok(Self::Subscribe),
            "get_offer" => Ok(Self::GetOffer),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for RecommendedActionAdVideoPreviewCallToAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ShopNow => write!(f, "shop_now"),
            Self::LearnMore => write!(f, "learn_more"),
            Self::SignUp => write!(f, "sign_up"),
            Self::Subscribe => write!(f, "subscribe"),
            Self::GetOffer => write!(f, "get_offer"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
