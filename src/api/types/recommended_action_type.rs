pub use crate::prelude::*;

/// What kind of change the action makes. New values can be added, so skip an action whose type you do not know.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RecommendedActionType {
    CreateMessageAutomation,
    CreateEmailAutomation,
    SendMessageBlast,
    SendEmailBlast,
    BlastCustomersForFeedback,
    TestRevisedChatAutomation,
    TestRevisedEmailAutomation,
    TestRevisedAutomation,
    RequestCardUpdateAfterFailedRenewal,
    SendTrialEndingReminder,
    AskWhySubscribersAreCancelling,
    SendFirstPurchaseFollowUpOffer,
    SendNewLeadsProductOffer,
    WelcomeNewMembers,
    FollowUpAfterLesson,
    FollowUpRefunds,
    RespondToDisputes,
    AcknowledgeResolutionCases,
    FollowUpDecidedCases,
    AnnounceNewInvoices,
    SendOverdueInvoiceReminder,
    ThankInvoicePayers,
    ReviseLandingPage,
    FixBrokenWebsite,
    FixConversionTracking,
    TrackEarlierPurchaseStep,
    FixAdTrackingHandoff,
    ImproveSeo,
    ImproveSiteSpeed,
    GenerateBlogPosts,
    CreateWebsite,
    AddSeasonalCampaign,
    AddOrderBump,
    AddEmailSignupForm,
    AddCompetitorComparison,
    AddAnnualPlan,
    AddPaymentPlan,
    AddFreeTrial,
    ShowVerifiedReviews,
    TestCheckoutChange,
    AddPaymentMethod,
    TestBrandedCheckout,
    CreateAndLaunchAdCampaign,
    LaunchStaticAdCampaign,
    RefreshAdCreative,
    CreateAdVariation,
    ChangeAdConversionEvent,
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
            Self::BlastCustomersForFeedback => {
                serializer.serialize_str("blast_customers_for_feedback")
            }
            Self::TestRevisedChatAutomation => {
                serializer.serialize_str("test_revised_chat_automation")
            }
            Self::TestRevisedEmailAutomation => {
                serializer.serialize_str("test_revised_email_automation")
            }
            Self::TestRevisedAutomation => serializer.serialize_str("test_revised_automation"),
            Self::RequestCardUpdateAfterFailedRenewal => {
                serializer.serialize_str("request_card_update_after_failed_renewal")
            }
            Self::SendTrialEndingReminder => serializer.serialize_str("send_trial_ending_reminder"),
            Self::AskWhySubscribersAreCancelling => {
                serializer.serialize_str("ask_why_subscribers_are_cancelling")
            }
            Self::SendFirstPurchaseFollowUpOffer => {
                serializer.serialize_str("send_first_purchase_follow_up_offer")
            }
            Self::SendNewLeadsProductOffer => {
                serializer.serialize_str("send_new_leads_product_offer")
            }
            Self::WelcomeNewMembers => serializer.serialize_str("welcome_new_members"),
            Self::FollowUpAfterLesson => serializer.serialize_str("follow_up_after_lesson"),
            Self::FollowUpRefunds => serializer.serialize_str("follow_up_refunds"),
            Self::RespondToDisputes => serializer.serialize_str("respond_to_disputes"),
            Self::AcknowledgeResolutionCases => {
                serializer.serialize_str("acknowledge_resolution_cases")
            }
            Self::FollowUpDecidedCases => serializer.serialize_str("follow_up_decided_cases"),
            Self::AnnounceNewInvoices => serializer.serialize_str("announce_new_invoices"),
            Self::SendOverdueInvoiceReminder => {
                serializer.serialize_str("send_overdue_invoice_reminder")
            }
            Self::ThankInvoicePayers => serializer.serialize_str("thank_invoice_payers"),
            Self::ReviseLandingPage => serializer.serialize_str("revise_landing_page"),
            Self::FixBrokenWebsite => serializer.serialize_str("fix_broken_website"),
            Self::FixConversionTracking => serializer.serialize_str("fix_conversion_tracking"),
            Self::TrackEarlierPurchaseStep => {
                serializer.serialize_str("track_earlier_purchase_step")
            }
            Self::FixAdTrackingHandoff => serializer.serialize_str("fix_ad_tracking_handoff"),
            Self::ImproveSeo => serializer.serialize_str("improve_seo"),
            Self::ImproveSiteSpeed => serializer.serialize_str("improve_site_speed"),
            Self::GenerateBlogPosts => serializer.serialize_str("generate_blog_posts"),
            Self::CreateWebsite => serializer.serialize_str("create_website"),
            Self::AddSeasonalCampaign => serializer.serialize_str("add_seasonal_campaign"),
            Self::AddOrderBump => serializer.serialize_str("add_order_bump"),
            Self::AddEmailSignupForm => serializer.serialize_str("add_email_signup_form"),
            Self::AddCompetitorComparison => serializer.serialize_str("add_competitor_comparison"),
            Self::AddAnnualPlan => serializer.serialize_str("add_annual_plan"),
            Self::AddPaymentPlan => serializer.serialize_str("add_payment_plan"),
            Self::AddFreeTrial => serializer.serialize_str("add_free_trial"),
            Self::ShowVerifiedReviews => serializer.serialize_str("show_verified_reviews"),
            Self::TestCheckoutChange => serializer.serialize_str("test_checkout_change"),
            Self::AddPaymentMethod => serializer.serialize_str("add_payment_method"),
            Self::TestBrandedCheckout => serializer.serialize_str("test_branded_checkout"),
            Self::CreateAndLaunchAdCampaign => {
                serializer.serialize_str("create_and_launch_ad_campaign")
            }
            Self::LaunchStaticAdCampaign => serializer.serialize_str("launch_static_ad_campaign"),
            Self::RefreshAdCreative => serializer.serialize_str("refresh_ad_creative"),
            Self::CreateAdVariation => serializer.serialize_str("create_ad_variation"),
            Self::ChangeAdConversionEvent => serializer.serialize_str("change_ad_conversion_event"),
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
            "blast_customers_for_feedback" => Ok(Self::BlastCustomersForFeedback),
            "test_revised_chat_automation" => Ok(Self::TestRevisedChatAutomation),
            "test_revised_email_automation" => Ok(Self::TestRevisedEmailAutomation),
            "test_revised_automation" => Ok(Self::TestRevisedAutomation),
            "request_card_update_after_failed_renewal" => {
                Ok(Self::RequestCardUpdateAfterFailedRenewal)
            }
            "send_trial_ending_reminder" => Ok(Self::SendTrialEndingReminder),
            "ask_why_subscribers_are_cancelling" => Ok(Self::AskWhySubscribersAreCancelling),
            "send_first_purchase_follow_up_offer" => Ok(Self::SendFirstPurchaseFollowUpOffer),
            "send_new_leads_product_offer" => Ok(Self::SendNewLeadsProductOffer),
            "welcome_new_members" => Ok(Self::WelcomeNewMembers),
            "follow_up_after_lesson" => Ok(Self::FollowUpAfterLesson),
            "follow_up_refunds" => Ok(Self::FollowUpRefunds),
            "respond_to_disputes" => Ok(Self::RespondToDisputes),
            "acknowledge_resolution_cases" => Ok(Self::AcknowledgeResolutionCases),
            "follow_up_decided_cases" => Ok(Self::FollowUpDecidedCases),
            "announce_new_invoices" => Ok(Self::AnnounceNewInvoices),
            "send_overdue_invoice_reminder" => Ok(Self::SendOverdueInvoiceReminder),
            "thank_invoice_payers" => Ok(Self::ThankInvoicePayers),
            "revise_landing_page" => Ok(Self::ReviseLandingPage),
            "fix_broken_website" => Ok(Self::FixBrokenWebsite),
            "fix_conversion_tracking" => Ok(Self::FixConversionTracking),
            "track_earlier_purchase_step" => Ok(Self::TrackEarlierPurchaseStep),
            "fix_ad_tracking_handoff" => Ok(Self::FixAdTrackingHandoff),
            "improve_seo" => Ok(Self::ImproveSeo),
            "improve_site_speed" => Ok(Self::ImproveSiteSpeed),
            "generate_blog_posts" => Ok(Self::GenerateBlogPosts),
            "create_website" => Ok(Self::CreateWebsite),
            "add_seasonal_campaign" => Ok(Self::AddSeasonalCampaign),
            "add_order_bump" => Ok(Self::AddOrderBump),
            "add_email_signup_form" => Ok(Self::AddEmailSignupForm),
            "add_competitor_comparison" => Ok(Self::AddCompetitorComparison),
            "add_annual_plan" => Ok(Self::AddAnnualPlan),
            "add_payment_plan" => Ok(Self::AddPaymentPlan),
            "add_free_trial" => Ok(Self::AddFreeTrial),
            "show_verified_reviews" => Ok(Self::ShowVerifiedReviews),
            "test_checkout_change" => Ok(Self::TestCheckoutChange),
            "add_payment_method" => Ok(Self::AddPaymentMethod),
            "test_branded_checkout" => Ok(Self::TestBrandedCheckout),
            "create_and_launch_ad_campaign" => Ok(Self::CreateAndLaunchAdCampaign),
            "launch_static_ad_campaign" => Ok(Self::LaunchStaticAdCampaign),
            "refresh_ad_creative" => Ok(Self::RefreshAdCreative),
            "create_ad_variation" => Ok(Self::CreateAdVariation),
            "change_ad_conversion_event" => Ok(Self::ChangeAdConversionEvent),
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
            Self::BlastCustomersForFeedback => write!(f, "blast_customers_for_feedback"),
            Self::TestRevisedChatAutomation => write!(f, "test_revised_chat_automation"),
            Self::TestRevisedEmailAutomation => write!(f, "test_revised_email_automation"),
            Self::TestRevisedAutomation => write!(f, "test_revised_automation"),
            Self::RequestCardUpdateAfterFailedRenewal => {
                write!(f, "request_card_update_after_failed_renewal")
            }
            Self::SendTrialEndingReminder => write!(f, "send_trial_ending_reminder"),
            Self::AskWhySubscribersAreCancelling => write!(f, "ask_why_subscribers_are_cancelling"),
            Self::SendFirstPurchaseFollowUpOffer => {
                write!(f, "send_first_purchase_follow_up_offer")
            }
            Self::SendNewLeadsProductOffer => write!(f, "send_new_leads_product_offer"),
            Self::WelcomeNewMembers => write!(f, "welcome_new_members"),
            Self::FollowUpAfterLesson => write!(f, "follow_up_after_lesson"),
            Self::FollowUpRefunds => write!(f, "follow_up_refunds"),
            Self::RespondToDisputes => write!(f, "respond_to_disputes"),
            Self::AcknowledgeResolutionCases => write!(f, "acknowledge_resolution_cases"),
            Self::FollowUpDecidedCases => write!(f, "follow_up_decided_cases"),
            Self::AnnounceNewInvoices => write!(f, "announce_new_invoices"),
            Self::SendOverdueInvoiceReminder => write!(f, "send_overdue_invoice_reminder"),
            Self::ThankInvoicePayers => write!(f, "thank_invoice_payers"),
            Self::ReviseLandingPage => write!(f, "revise_landing_page"),
            Self::FixBrokenWebsite => write!(f, "fix_broken_website"),
            Self::FixConversionTracking => write!(f, "fix_conversion_tracking"),
            Self::TrackEarlierPurchaseStep => write!(f, "track_earlier_purchase_step"),
            Self::FixAdTrackingHandoff => write!(f, "fix_ad_tracking_handoff"),
            Self::ImproveSeo => write!(f, "improve_seo"),
            Self::ImproveSiteSpeed => write!(f, "improve_site_speed"),
            Self::GenerateBlogPosts => write!(f, "generate_blog_posts"),
            Self::CreateWebsite => write!(f, "create_website"),
            Self::AddSeasonalCampaign => write!(f, "add_seasonal_campaign"),
            Self::AddOrderBump => write!(f, "add_order_bump"),
            Self::AddEmailSignupForm => write!(f, "add_email_signup_form"),
            Self::AddCompetitorComparison => write!(f, "add_competitor_comparison"),
            Self::AddAnnualPlan => write!(f, "add_annual_plan"),
            Self::AddPaymentPlan => write!(f, "add_payment_plan"),
            Self::AddFreeTrial => write!(f, "add_free_trial"),
            Self::ShowVerifiedReviews => write!(f, "show_verified_reviews"),
            Self::TestCheckoutChange => write!(f, "test_checkout_change"),
            Self::AddPaymentMethod => write!(f, "add_payment_method"),
            Self::TestBrandedCheckout => write!(f, "test_branded_checkout"),
            Self::CreateAndLaunchAdCampaign => write!(f, "create_and_launch_ad_campaign"),
            Self::LaunchStaticAdCampaign => write!(f, "launch_static_ad_campaign"),
            Self::RefreshAdCreative => write!(f, "refresh_ad_creative"),
            Self::CreateAdVariation => write!(f, "create_ad_variation"),
            Self::ChangeAdConversionEvent => write!(f, "change_ad_conversion_event"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
