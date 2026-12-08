pub use crate::prelude::*;

/// Category of what the product sells. Whop uses it to choose the tax code of the product. On direct sales when the account's `tax_remitted_by` is `self`, a tax code on the product or the account takes priority. See [Tax Categories](/api-reference/products/tax-categories) for the meaning of each value. You cannot remove a category after you set it. A `null` value returns a `400`. If Whop set the category, an update that sends a different category returns a `409` with the code `tax_category_set_by_whop`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpdateProductsRequestTaxCategory {
    Community,
    Prerecorded,
    Downloads,
    Newsletter,
    Bundle,
    LivestreamBusiness,
    LivestreamPersonal,
    LearningMembershipWithLibrary,
    LearningMembershipLiveOnly,
    CoachingBusiness,
    CoachingPersonal,
    SoftwareBusiness,
    SoftwarePersonal,
    DoneForYou,
    InPersonBusiness,
    InPersonSocial,
    Physical,
    PhysicalBundle,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UpdateProductsRequestTaxCategory {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Community => serializer.serialize_str("community"),
            Self::Prerecorded => serializer.serialize_str("prerecorded"),
            Self::Downloads => serializer.serialize_str("downloads"),
            Self::Newsletter => serializer.serialize_str("newsletter"),
            Self::Bundle => serializer.serialize_str("bundle"),
            Self::LivestreamBusiness => serializer.serialize_str("livestream_business"),
            Self::LivestreamPersonal => serializer.serialize_str("livestream_personal"),
            Self::LearningMembershipWithLibrary => {
                serializer.serialize_str("learning_membership_with_library")
            }
            Self::LearningMembershipLiveOnly => {
                serializer.serialize_str("learning_membership_live_only")
            }
            Self::CoachingBusiness => serializer.serialize_str("coaching_business"),
            Self::CoachingPersonal => serializer.serialize_str("coaching_personal"),
            Self::SoftwareBusiness => serializer.serialize_str("software_business"),
            Self::SoftwarePersonal => serializer.serialize_str("software_personal"),
            Self::DoneForYou => serializer.serialize_str("done_for_you"),
            Self::InPersonBusiness => serializer.serialize_str("in_person_business"),
            Self::InPersonSocial => serializer.serialize_str("in_person_social"),
            Self::Physical => serializer.serialize_str("physical"),
            Self::PhysicalBundle => serializer.serialize_str("physical_bundle"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UpdateProductsRequestTaxCategory {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "community" => Ok(Self::Community),
            "prerecorded" => Ok(Self::Prerecorded),
            "downloads" => Ok(Self::Downloads),
            "newsletter" => Ok(Self::Newsletter),
            "bundle" => Ok(Self::Bundle),
            "livestream_business" => Ok(Self::LivestreamBusiness),
            "livestream_personal" => Ok(Self::LivestreamPersonal),
            "learning_membership_with_library" => Ok(Self::LearningMembershipWithLibrary),
            "learning_membership_live_only" => Ok(Self::LearningMembershipLiveOnly),
            "coaching_business" => Ok(Self::CoachingBusiness),
            "coaching_personal" => Ok(Self::CoachingPersonal),
            "software_business" => Ok(Self::SoftwareBusiness),
            "software_personal" => Ok(Self::SoftwarePersonal),
            "done_for_you" => Ok(Self::DoneForYou),
            "in_person_business" => Ok(Self::InPersonBusiness),
            "in_person_social" => Ok(Self::InPersonSocial),
            "physical" => Ok(Self::Physical),
            "physical_bundle" => Ok(Self::PhysicalBundle),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UpdateProductsRequestTaxCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Community => write!(f, "community"),
            Self::Prerecorded => write!(f, "prerecorded"),
            Self::Downloads => write!(f, "downloads"),
            Self::Newsletter => write!(f, "newsletter"),
            Self::Bundle => write!(f, "bundle"),
            Self::LivestreamBusiness => write!(f, "livestream_business"),
            Self::LivestreamPersonal => write!(f, "livestream_personal"),
            Self::LearningMembershipWithLibrary => write!(f, "learning_membership_with_library"),
            Self::LearningMembershipLiveOnly => write!(f, "learning_membership_live_only"),
            Self::CoachingBusiness => write!(f, "coaching_business"),
            Self::CoachingPersonal => write!(f, "coaching_personal"),
            Self::SoftwareBusiness => write!(f, "software_business"),
            Self::SoftwarePersonal => write!(f, "software_personal"),
            Self::DoneForYou => write!(f, "done_for_you"),
            Self::InPersonBusiness => write!(f, "in_person_business"),
            Self::InPersonSocial => write!(f, "in_person_social"),
            Self::Physical => write!(f, "physical"),
            Self::PhysicalBundle => write!(f, "physical_bundle"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
