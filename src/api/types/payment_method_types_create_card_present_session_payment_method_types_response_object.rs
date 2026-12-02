pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CreateCardPresentSessionPaymentMethodTypesResponseObject {
    #[serde(rename = "payment_method_type_session")]
    PaymentMethodTypeSession,
}
impl fmt::Display for CreateCardPresentSessionPaymentMethodTypesResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PaymentMethodTypeSession => "payment_method_type_session",
        };
        write!(f, "{}", s)
    }
}
