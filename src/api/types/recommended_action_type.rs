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
    ImproveLandingPage,
    FixBrokenWebsite,
    ImproveSeo,
    ImproveSiteSpeed,
    CreateWebsite,
    AddSeasonalCampaign,
    AddOrderBump,
    AddLeadCapture,
    AddCompetitorComparison,
    OptimizeCheckout,
    AddPaymentMethod,
    MakeCheckoutOnbrand,
    CreateAndLaunchAdCampaign,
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
            Self::ImproveLandingPage => serializer.serialize_str("improve_landing_page"),
            Self::FixBrokenWebsite => serializer.serialize_str("fix_broken_website"),
            Self::ImproveSeo => serializer.serialize_str("improve_seo"),
            Self::ImproveSiteSpeed => serializer.serialize_str("improve_site_speed"),
            Self::CreateWebsite => serializer.serialize_str("create_website"),
            Self::AddSeasonalCampaign => serializer.serialize_str("add_seasonal_campaign"),
            Self::AddOrderBump => serializer.serialize_str("add_order_bump"),
            Self::AddLeadCapture => serializer.serialize_str("add_lead_capture"),
            Self::AddCompetitorComparison => serializer.serialize_str("add_competitor_comparison"),
            Self::OptimizeCheckout => serializer.serialize_str("optimize_checkout"),
            Self::AddPaymentMethod => serializer.serialize_str("add_payment_method"),
            Self::MakeCheckoutOnbrand => serializer.serialize_str("make_checkout_onbrand"),
            Self::CreateAndLaunchAdCampaign => {
                serializer.serialize_str("create_and_launch_ad_campaign")
            }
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
            "improve_landing_page" => Ok(Self::ImproveLandingPage),
            "fix_broken_website" => Ok(Self::FixBrokenWebsite),
            "improve_seo" => Ok(Self::ImproveSeo),
            "improve_site_speed" => Ok(Self::ImproveSiteSpeed),
            "create_website" => Ok(Self::CreateWebsite),
            "add_seasonal_campaign" => Ok(Self::AddSeasonalCampaign),
            "add_order_bump" => Ok(Self::AddOrderBump),
            "add_lead_capture" => Ok(Self::AddLeadCapture),
            "add_competitor_comparison" => Ok(Self::AddCompetitorComparison),
            "optimize_checkout" => Ok(Self::OptimizeCheckout),
            "add_payment_method" => Ok(Self::AddPaymentMethod),
            "make_checkout_onbrand" => Ok(Self::MakeCheckoutOnbrand),
            "create_and_launch_ad_campaign" => Ok(Self::CreateAndLaunchAdCampaign),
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
            Self::ImproveLandingPage => write!(f, "improve_landing_page"),
            Self::FixBrokenWebsite => write!(f, "fix_broken_website"),
            Self::ImproveSeo => write!(f, "improve_seo"),
            Self::ImproveSiteSpeed => write!(f, "improve_site_speed"),
            Self::CreateWebsite => write!(f, "create_website"),
            Self::AddSeasonalCampaign => write!(f, "add_seasonal_campaign"),
            Self::AddOrderBump => write!(f, "add_order_bump"),
            Self::AddLeadCapture => write!(f, "add_lead_capture"),
            Self::AddCompetitorComparison => write!(f, "add_competitor_comparison"),
            Self::OptimizeCheckout => write!(f, "optimize_checkout"),
            Self::AddPaymentMethod => write!(f, "add_payment_method"),
            Self::MakeCheckoutOnbrand => write!(f, "make_checkout_onbrand"),
            Self::CreateAndLaunchAdCampaign => write!(f, "create_and_launch_ad_campaign"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
