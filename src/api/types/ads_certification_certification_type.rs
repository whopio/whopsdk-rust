pub use crate::prelude::*;

/// The certification, such as `prescription_drug_ads` for a LegitScript certification.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AdsCertificationCertificationType {
    #[serde(rename = "prescription_drug_ads")]
    PrescriptionDrugAds,
}
impl fmt::Display for AdsCertificationCertificationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PrescriptionDrugAds => "prescription_drug_ads",
        };
        write!(f, "{}", s)
    }
}
