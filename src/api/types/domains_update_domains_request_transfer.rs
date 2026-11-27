pub use crate::prelude::*;

/// Move a domain registered through Whop out of this account. For `internal`, turning it on returns a code in `transfer.code`. The receiving account enters it as `registration.auth_code` on its own copy of the domain. Whop then removes the domain's email, email addresses and Apple Pay from this account. It moves the registration with its expiry and stops charging this account to renew it. Then it removes the domain from this account. Pass `null` to turn it off and invalidate the code, until another account has entered it. For `external`, Whop unlocks the domain at its registrar. Then it turns off the domain's website, email, Apple Pay, pixel, subdomains and DNS. After that, `transfer.code` shows the registrar's auth code for the new registrar. The domain leaves this account when the transfer completes. Pass `null` before then to lock the domain again and keep its registration on Whop.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateDomainsRequestTransfer {
    /// Where the domain moves. `internal` moves it to another Whop account. `external` moves it to another registrar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<UpdateDomainsRequestTransferDestination>,
}

impl UpdateDomainsRequestTransfer {
    pub fn builder() -> UpdateDomainsRequestTransferBuilder {
        <UpdateDomainsRequestTransferBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateDomainsRequestTransferBuilder {
    destination: Option<UpdateDomainsRequestTransferDestination>,
}

impl UpdateDomainsRequestTransferBuilder {
    pub fn destination(mut self, value: UpdateDomainsRequestTransferDestination) -> Self {
        self.destination = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateDomainsRequestTransfer`].
    pub fn build(self) -> Result<UpdateDomainsRequestTransfer, BuildError> {
        Ok(UpdateDomainsRequestTransfer {
            destination: self.destination,
        })
    }
}
