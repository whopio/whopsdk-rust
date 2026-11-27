pub use crate::prelude::*;

/// Payment controls to change. Only `resolution_center_auto_refund` can change. Whop ignores the other fields, so you can send back the object from `GET`. Requires the `payment:resolution_center` and `company:balance:read` scopes.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateAccountsRequestPaymentControls {
    /// Settings for automatic refunds of Resolution Center cases. Fields you leave out keep their value. A threshold change while `locked` is `true` returns a `403`. You can send back the object from `GET` unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution_center_auto_refund:
        Option<UpdateAccountsRequestPaymentControlsResolutionCenterAutoRefund>,
}

impl UpdateAccountsRequestPaymentControls {
    pub fn builder() -> UpdateAccountsRequestPaymentControlsBuilder {
        <UpdateAccountsRequestPaymentControlsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAccountsRequestPaymentControlsBuilder {
    resolution_center_auto_refund:
        Option<UpdateAccountsRequestPaymentControlsResolutionCenterAutoRefund>,
}

impl UpdateAccountsRequestPaymentControlsBuilder {
    pub fn resolution_center_auto_refund(
        mut self,
        value: UpdateAccountsRequestPaymentControlsResolutionCenterAutoRefund,
    ) -> Self {
        self.resolution_center_auto_refund = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAccountsRequestPaymentControls`].
    pub fn build(self) -> Result<UpdateAccountsRequestPaymentControls, BuildError> {
        Ok(UpdateAccountsRequestPaymentControls {
            resolution_center_auto_refund: self.resolution_center_auto_refund,
        })
    }
}
