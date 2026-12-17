pub use crate::prelude::*;

/// What kind of change the action makes. New values can be added, so skip an action whose type you do not know.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RecommendedActionType {
    CreateMessageAutomation,
    CreateEmailAutomation,
    SendMessageBlast,
    SendEmailBlast,
    OptimizeMessageAutomation,
    OptimizeEmailAutomation,
    RecoverFailedRenewals,
    ConvertTrials,
    SaveCancellingMembers,
    CrossSellAfterFirstPurchase,
    NurtureCapturedLeads,
    WelcomeNewMembers,
    EncourageLessonProgress,
    FollowUpRefunds,
    RespondToDisputes,
    AcknowledgeResolutionCases,
    FollowUpDecidedCases,
    AnnounceNewInvoices,
    CollectPastDueInvoices,
    ThankInvoicePayers,
    ImproveLandingPage,
    FixBrokenWebsite,
    FixConversionTracking,
    TrackBuyerIntent,
    PreserveAdAttribution,
    ImproveSeo,
    ImproveSiteSpeed,
    GenerateBlogPosts,
    CreateWebsite,
    AddSeasonalCampaign,
    AddOrderBump,
    AddLeadCapture,
    AddCompetitorComparison,
    AddAnnualPlan,
    AddPaymentPlan,
    AddFreeTrial,
    AddSocialProof,
    OptimizeCheckout,
    AddPaymentMethod,
    MakeCheckoutOnbrand,
    CreateAndLaunchAdCampaign,
    RefreshAdCreative,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for RecommendedActionType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::CreateMessageAutomation => serializer.serialize_str("create_message_automation"),
            Self::CreateEmailAutomation => serializer.serialize_str("create_email_automation"),
            Self::SendMessageBlast => serializer.serialize_str("send_message_blast"),
            Self::SendEmailBlast => serializer.serialize_str("send_email_blast"),
            Self::OptimizeMessageAutomation => {
                serializer.serialize_str("optimize_message_automation")
            }
            Self::OptimizeEmailAutomation => serializer.serialize_str("optimize_email_automation"),
            Self::RecoverFailedRenewals => serializer.serialize_str("recover_failed_renewals"),
            Self::ConvertTrials => serializer.serialize_str("convert_trials"),
            Self::SaveCancellingMembers => serializer.serialize_str("save_cancelling_members"),
            Self::CrossSellAfterFirstPurchase => {
                serializer.serialize_str("cross_sell_after_first_purchase")
            }
            Self::NurtureCapturedLeads => serializer.serialize_str("nurture_captured_leads"),
            Self::WelcomeNewMembers => serializer.serialize_str("welcome_new_members"),
            Self::EncourageLessonProgress => serializer.serialize_str("encourage_lesson_progress"),
            Self::FollowUpRefunds => serializer.serialize_str("follow_up_refunds"),
            Self::RespondToDisputes => serializer.serialize_str("respond_to_disputes"),
            Self::AcknowledgeResolutionCases => {
                serializer.serialize_str("acknowledge_resolution_cases")
            }
            Self::FollowUpDecidedCases => serializer.serialize_str("follow_up_decided_cases"),
            Self::AnnounceNewInvoices => serializer.serialize_str("announce_new_invoices"),
            Self::CollectPastDueInvoices => serializer.serialize_str("collect_past_due_invoices"),
            Self::ThankInvoicePayers => serializer.serialize_str("thank_invoice_payers"),
            Self::ImproveLandingPage => serializer.serialize_str("improve_landing_page"),
            Self::FixBrokenWebsite => serializer.serialize_str("fix_broken_website"),
            Self::FixConversionTracking => serializer.serialize_str("fix_conversion_tracking"),
            Self::TrackBuyerIntent => serializer.serialize_str("track_buyer_intent"),
            Self::PreserveAdAttribution => serializer.serialize_str("preserve_ad_attribution"),
            Self::ImproveSeo => serializer.serialize_str("improve_seo"),
            Self::ImproveSiteSpeed => serializer.serialize_str("improve_site_speed"),
            Self::GenerateBlogPosts => serializer.serialize_str("generate_blog_posts"),
            Self::CreateWebsite => serializer.serialize_str("create_website"),
            Self::AddSeasonalCampaign => serializer.serialize_str("add_seasonal_campaign"),
            Self::AddOrderBump => serializer.serialize_str("add_order_bump"),
            Self::AddLeadCapture => serializer.serialize_str("add_lead_capture"),
            Self::AddCompetitorComparison => serializer.serialize_str("add_competitor_comparison"),
            Self::AddAnnualPlan => serializer.serialize_str("add_annual_plan"),
            Self::AddPaymentPlan => serializer.serialize_str("add_payment_plan"),
            Self::AddFreeTrial => serializer.serialize_str("add_free_trial"),
            Self::AddSocialProof => serializer.serialize_str("add_social_proof"),
            Self::OptimizeCheckout => serializer.serialize_str("optimize_checkout"),
            Self::AddPaymentMethod => serializer.serialize_str("add_payment_method"),
            Self::MakeCheckoutOnbrand => serializer.serialize_str("make_checkout_onbrand"),
            Self::CreateAndLaunchAdCampaign => {
                serializer.serialize_str("create_and_launch_ad_campaign")
            }
            Self::RefreshAdCreative => serializer.serialize_str("refresh_ad_creative"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for RecommendedActionType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "create_message_automation" => Ok(Self::CreateMessageAutomation),
            "create_email_automation" => Ok(Self::CreateEmailAutomation),
            "send_message_blast" => Ok(Self::SendMessageBlast),
            "send_email_blast" => Ok(Self::SendEmailBlast),
            "optimize_message_automation" => Ok(Self::OptimizeMessageAutomation),
            "optimize_email_automation" => Ok(Self::OptimizeEmailAutomation),
            "recover_failed_renewals" => Ok(Self::RecoverFailedRenewals),
            "convert_trials" => Ok(Self::ConvertTrials),
            "save_cancelling_members" => Ok(Self::SaveCancellingMembers),
            "cross_sell_after_first_purchase" => Ok(Self::CrossSellAfterFirstPurchase),
            "nurture_captured_leads" => Ok(Self::NurtureCapturedLeads),
            "welcome_new_members" => Ok(Self::WelcomeNewMembers),
            "encourage_lesson_progress" => Ok(Self::EncourageLessonProgress),
            "follow_up_refunds" => Ok(Self::FollowUpRefunds),
            "respond_to_disputes" => Ok(Self::RespondToDisputes),
            "acknowledge_resolution_cases" => Ok(Self::AcknowledgeResolutionCases),
            "follow_up_decided_cases" => Ok(Self::FollowUpDecidedCases),
            "announce_new_invoices" => Ok(Self::AnnounceNewInvoices),
            "collect_past_due_invoices" => Ok(Self::CollectPastDueInvoices),
            "thank_invoice_payers" => Ok(Self::ThankInvoicePayers),
            "improve_landing_page" => Ok(Self::ImproveLandingPage),
            "fix_broken_website" => Ok(Self::FixBrokenWebsite),
            "fix_conversion_tracking" => Ok(Self::FixConversionTracking),
            "track_buyer_intent" => Ok(Self::TrackBuyerIntent),
            "preserve_ad_attribution" => Ok(Self::PreserveAdAttribution),
            "improve_seo" => Ok(Self::ImproveSeo),
            "improve_site_speed" => Ok(Self::ImproveSiteSpeed),
            "generate_blog_posts" => Ok(Self::GenerateBlogPosts),
            "create_website" => Ok(Self::CreateWebsite),
            "add_seasonal_campaign" => Ok(Self::AddSeasonalCampaign),
            "add_order_bump" => Ok(Self::AddOrderBump),
            "add_lead_capture" => Ok(Self::AddLeadCapture),
            "add_competitor_comparison" => Ok(Self::AddCompetitorComparison),
            "add_annual_plan" => Ok(Self::AddAnnualPlan),
            "add_payment_plan" => Ok(Self::AddPaymentPlan),
            "add_free_trial" => Ok(Self::AddFreeTrial),
            "add_social_proof" => Ok(Self::AddSocialProof),
            "optimize_checkout" => Ok(Self::OptimizeCheckout),
            "add_payment_method" => Ok(Self::AddPaymentMethod),
            "make_checkout_onbrand" => Ok(Self::MakeCheckoutOnbrand),
            "create_and_launch_ad_campaign" => Ok(Self::CreateAndLaunchAdCampaign),
            "refresh_ad_creative" => Ok(Self::RefreshAdCreative),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for RecommendedActionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreateMessageAutomation => write!(f, "create_message_automation"),
            Self::CreateEmailAutomation => write!(f, "create_email_automation"),
            Self::SendMessageBlast => write!(f, "send_message_blast"),
            Self::SendEmailBlast => write!(f, "send_email_blast"),
            Self::OptimizeMessageAutomation => write!(f, "optimize_message_automation"),
            Self::OptimizeEmailAutomation => write!(f, "optimize_email_automation"),
            Self::RecoverFailedRenewals => write!(f, "recover_failed_renewals"),
            Self::ConvertTrials => write!(f, "convert_trials"),
            Self::SaveCancellingMembers => write!(f, "save_cancelling_members"),
            Self::CrossSellAfterFirstPurchase => write!(f, "cross_sell_after_first_purchase"),
            Self::NurtureCapturedLeads => write!(f, "nurture_captured_leads"),
            Self::WelcomeNewMembers => write!(f, "welcome_new_members"),
            Self::EncourageLessonProgress => write!(f, "encourage_lesson_progress"),
            Self::FollowUpRefunds => write!(f, "follow_up_refunds"),
            Self::RespondToDisputes => write!(f, "respond_to_disputes"),
            Self::AcknowledgeResolutionCases => write!(f, "acknowledge_resolution_cases"),
            Self::FollowUpDecidedCases => write!(f, "follow_up_decided_cases"),
            Self::AnnounceNewInvoices => write!(f, "announce_new_invoices"),
            Self::CollectPastDueInvoices => write!(f, "collect_past_due_invoices"),
            Self::ThankInvoicePayers => write!(f, "thank_invoice_payers"),
            Self::ImproveLandingPage => write!(f, "improve_landing_page"),
            Self::FixBrokenWebsite => write!(f, "fix_broken_website"),
            Self::FixConversionTracking => write!(f, "fix_conversion_tracking"),
            Self::TrackBuyerIntent => write!(f, "track_buyer_intent"),
            Self::PreserveAdAttribution => write!(f, "preserve_ad_attribution"),
            Self::ImproveSeo => write!(f, "improve_seo"),
            Self::ImproveSiteSpeed => write!(f, "improve_site_speed"),
            Self::GenerateBlogPosts => write!(f, "generate_blog_posts"),
            Self::CreateWebsite => write!(f, "create_website"),
            Self::AddSeasonalCampaign => write!(f, "add_seasonal_campaign"),
            Self::AddOrderBump => write!(f, "add_order_bump"),
            Self::AddLeadCapture => write!(f, "add_lead_capture"),
            Self::AddCompetitorComparison => write!(f, "add_competitor_comparison"),
            Self::AddAnnualPlan => write!(f, "add_annual_plan"),
            Self::AddPaymentPlan => write!(f, "add_payment_plan"),
            Self::AddFreeTrial => write!(f, "add_free_trial"),
            Self::AddSocialProof => write!(f, "add_social_proof"),
            Self::OptimizeCheckout => write!(f, "optimize_checkout"),
            Self::AddPaymentMethod => write!(f, "add_payment_method"),
            Self::MakeCheckoutOnbrand => write!(f, "make_checkout_onbrand"),
            Self::CreateAndLaunchAdCampaign => write!(f, "create_and_launch_ad_campaign"),
            Self::RefreshAdCreative => write!(f, "refresh_ad_creative"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
