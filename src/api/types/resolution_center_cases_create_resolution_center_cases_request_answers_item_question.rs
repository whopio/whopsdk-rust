pub use crate::prelude::*;

/// The question this answers.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateResolutionCenterCasesRequestAnswersItemQuestion {
    Purchased,
    RecognizesPurchase,
    ComplaintKind,
    MissingItems,
    ExpectedBy,
    Promised,
    PromisedLink,
    ReceivedInstead,
    QualityIssue,
    ContactedMerchant,
    ContactedOn,
    MerchantReply,
    Extra,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateResolutionCenterCasesRequestAnswersItemQuestion {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Purchased => serializer.serialize_str("purchased"),
            Self::RecognizesPurchase => serializer.serialize_str("recognizes_purchase"),
            Self::ComplaintKind => serializer.serialize_str("complaint_kind"),
            Self::MissingItems => serializer.serialize_str("missing_items"),
            Self::ExpectedBy => serializer.serialize_str("expected_by"),
            Self::Promised => serializer.serialize_str("promised"),
            Self::PromisedLink => serializer.serialize_str("promised_link"),
            Self::ReceivedInstead => serializer.serialize_str("received_instead"),
            Self::QualityIssue => serializer.serialize_str("quality_issue"),
            Self::ContactedMerchant => serializer.serialize_str("contacted_merchant"),
            Self::ContactedOn => serializer.serialize_str("contacted_on"),
            Self::MerchantReply => serializer.serialize_str("merchant_reply"),
            Self::Extra => serializer.serialize_str("extra"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateResolutionCenterCasesRequestAnswersItemQuestion {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "purchased" => Ok(Self::Purchased),
            "recognizes_purchase" => Ok(Self::RecognizesPurchase),
            "complaint_kind" => Ok(Self::ComplaintKind),
            "missing_items" => Ok(Self::MissingItems),
            "expected_by" => Ok(Self::ExpectedBy),
            "promised" => Ok(Self::Promised),
            "promised_link" => Ok(Self::PromisedLink),
            "received_instead" => Ok(Self::ReceivedInstead),
            "quality_issue" => Ok(Self::QualityIssue),
            "contacted_merchant" => Ok(Self::ContactedMerchant),
            "contacted_on" => Ok(Self::ContactedOn),
            "merchant_reply" => Ok(Self::MerchantReply),
            "extra" => Ok(Self::Extra),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateResolutionCenterCasesRequestAnswersItemQuestion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Purchased => write!(f, "purchased"),
            Self::RecognizesPurchase => write!(f, "recognizes_purchase"),
            Self::ComplaintKind => write!(f, "complaint_kind"),
            Self::MissingItems => write!(f, "missing_items"),
            Self::ExpectedBy => write!(f, "expected_by"),
            Self::Promised => write!(f, "promised"),
            Self::PromisedLink => write!(f, "promised_link"),
            Self::ReceivedInstead => write!(f, "received_instead"),
            Self::QualityIssue => write!(f, "quality_issue"),
            Self::ContactedMerchant => write!(f, "contacted_merchant"),
            Self::ContactedOn => write!(f, "contacted_on"),
            Self::MerchantReply => write!(f, "merchant_reply"),
            Self::Extra => write!(f, "extra"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
