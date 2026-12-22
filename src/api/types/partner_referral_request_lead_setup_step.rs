pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PartnerReferralRequestLeadSetupStep {
    /// The setup step. `kyc` is identity or business verification. `checkout_limit` is a higher checkout price limit.
    pub action: PartnerReferralRequestLeadSetupStepAction,
    /// `incomplete` until Whop approves the step for the business. `completed` when Whop approved it and the partner is not credited for it. `activated` when Whop approved it and the partner helped with it.
    pub status: PartnerReferralRequestLeadSetupStepStatus,
}

impl PartnerReferralRequestLeadSetupStep {
    pub fn builder() -> PartnerReferralRequestLeadSetupStepBuilder {
        <PartnerReferralRequestLeadSetupStepBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PartnerReferralRequestLeadSetupStepBuilder {
    action: Option<PartnerReferralRequestLeadSetupStepAction>,
    status: Option<PartnerReferralRequestLeadSetupStepStatus>,
}

impl PartnerReferralRequestLeadSetupStepBuilder {
    pub fn action(mut self, value: PartnerReferralRequestLeadSetupStepAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn status(mut self, value: PartnerReferralRequestLeadSetupStepStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PartnerReferralRequestLeadSetupStep`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](PartnerReferralRequestLeadSetupStepBuilder::action)
    /// - [`status`](PartnerReferralRequestLeadSetupStepBuilder::status)
    pub fn build(self) -> Result<PartnerReferralRequestLeadSetupStep, BuildError> {
        Ok(PartnerReferralRequestLeadSetupStep {
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
