pub use crate::prelude::*;

/// What the holder must do; new values may be added, so handle unknown actions gracefully
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AccountRequiredActionAction {
    DepositFunds,
    ReviewHeldPayments,
    SubmitInformationRequest,
    UpdateAutomaticWithdrawalMethod,
    ReauthorizePayoutMethods,
    UpdatePayoutMethod,
    UpdatePayoutProfile,
    CardUsageReview,
    VerifyIdentity,
    ScaleAccountSetup,
    SignFormationDocuments,
    ConfigureTaxRemitter,
    AddVatRegistration,
    ConfirmTaxDetails,
    AcceptPayoutTerms,
    EnableTwoFactorAuthentication,
    RespondToAbuseReport,
    UpdateExternalAccount,
    NegativeBalanceRepayment,
    ReviewSalesTaxThresholds,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AccountRequiredActionAction {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::DepositFunds => serializer.serialize_str("deposit_funds"),
            Self::ReviewHeldPayments => serializer.serialize_str("review_held_payments"),
            Self::SubmitInformationRequest => {
                serializer.serialize_str("submit_information_request")
            }
            Self::UpdateAutomaticWithdrawalMethod => {
                serializer.serialize_str("update_automatic_withdrawal_method")
            }
            Self::ReauthorizePayoutMethods => {
                serializer.serialize_str("reauthorize_payout_methods")
            }
            Self::UpdatePayoutMethod => serializer.serialize_str("update_payout_method"),
            Self::UpdatePayoutProfile => serializer.serialize_str("update_payout_profile"),
            Self::CardUsageReview => serializer.serialize_str("card_usage_review"),
            Self::VerifyIdentity => serializer.serialize_str("verify_identity"),
            Self::ScaleAccountSetup => serializer.serialize_str("scale_account_setup"),
            Self::SignFormationDocuments => serializer.serialize_str("sign_formation_documents"),
            Self::ConfigureTaxRemitter => serializer.serialize_str("configure_tax_remitter"),
            Self::AddVatRegistration => serializer.serialize_str("add_vat_registration"),
            Self::ConfirmTaxDetails => serializer.serialize_str("confirm_tax_details"),
            Self::AcceptPayoutTerms => serializer.serialize_str("accept_payout_terms"),
            Self::EnableTwoFactorAuthentication => {
                serializer.serialize_str("enable_two_factor_authentication")
            }
            Self::RespondToAbuseReport => serializer.serialize_str("respond_to_abuse_report"),
            Self::UpdateExternalAccount => serializer.serialize_str("update_external_account"),
            Self::NegativeBalanceRepayment => {
                serializer.serialize_str("negative_balance_repayment")
            }
            Self::ReviewSalesTaxThresholds => {
                serializer.serialize_str("review_sales_tax_thresholds")
            }
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AccountRequiredActionAction {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "deposit_funds" => Ok(Self::DepositFunds),
            "review_held_payments" => Ok(Self::ReviewHeldPayments),
            "submit_information_request" => Ok(Self::SubmitInformationRequest),
            "update_automatic_withdrawal_method" => Ok(Self::UpdateAutomaticWithdrawalMethod),
            "reauthorize_payout_methods" => Ok(Self::ReauthorizePayoutMethods),
            "update_payout_method" => Ok(Self::UpdatePayoutMethod),
            "update_payout_profile" => Ok(Self::UpdatePayoutProfile),
            "card_usage_review" => Ok(Self::CardUsageReview),
            "verify_identity" => Ok(Self::VerifyIdentity),
            "scale_account_setup" => Ok(Self::ScaleAccountSetup),
            "sign_formation_documents" => Ok(Self::SignFormationDocuments),
            "configure_tax_remitter" => Ok(Self::ConfigureTaxRemitter),
            "add_vat_registration" => Ok(Self::AddVatRegistration),
            "confirm_tax_details" => Ok(Self::ConfirmTaxDetails),
            "accept_payout_terms" => Ok(Self::AcceptPayoutTerms),
            "enable_two_factor_authentication" => Ok(Self::EnableTwoFactorAuthentication),
            "respond_to_abuse_report" => Ok(Self::RespondToAbuseReport),
            "update_external_account" => Ok(Self::UpdateExternalAccount),
            "negative_balance_repayment" => Ok(Self::NegativeBalanceRepayment),
            "review_sales_tax_thresholds" => Ok(Self::ReviewSalesTaxThresholds),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AccountRequiredActionAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DepositFunds => write!(f, "deposit_funds"),
            Self::ReviewHeldPayments => write!(f, "review_held_payments"),
            Self::SubmitInformationRequest => write!(f, "submit_information_request"),
            Self::UpdateAutomaticWithdrawalMethod => {
                write!(f, "update_automatic_withdrawal_method")
            }
            Self::ReauthorizePayoutMethods => write!(f, "reauthorize_payout_methods"),
            Self::UpdatePayoutMethod => write!(f, "update_payout_method"),
            Self::UpdatePayoutProfile => write!(f, "update_payout_profile"),
            Self::CardUsageReview => write!(f, "card_usage_review"),
            Self::VerifyIdentity => write!(f, "verify_identity"),
            Self::ScaleAccountSetup => write!(f, "scale_account_setup"),
            Self::SignFormationDocuments => write!(f, "sign_formation_documents"),
            Self::ConfigureTaxRemitter => write!(f, "configure_tax_remitter"),
            Self::AddVatRegistration => write!(f, "add_vat_registration"),
            Self::ConfirmTaxDetails => write!(f, "confirm_tax_details"),
            Self::AcceptPayoutTerms => write!(f, "accept_payout_terms"),
            Self::EnableTwoFactorAuthentication => write!(f, "enable_two_factor_authentication"),
            Self::RespondToAbuseReport => write!(f, "respond_to_abuse_report"),
            Self::UpdateExternalAccount => write!(f, "update_external_account"),
            Self::NegativeBalanceRepayment => write!(f, "negative_balance_repayment"),
            Self::ReviewSalesTaxThresholds => write!(f, "review_sales_tax_thresholds"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
