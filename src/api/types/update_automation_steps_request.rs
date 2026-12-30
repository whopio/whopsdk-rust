pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateAutomationStepsRequest {
    /// What the step does: `wait` holds the member for `config.delay_seconds`, `email` emails them, and `message` sends them a message from a team member. `handwritten_card` mails them a handwritten card from the account owner for $3, paid with the account's `handwritten_cards_payment_method` preference. `logic_branch` sends them down one of `config.branches`. A draft step can switch between `email`, `message` and `handwritten_card`, which clears `config`. A `wait` or a `logic_branch` can't become another kind of step, or the other way round.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_type: Option<UpdateAutomationStepsRequestActionType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<AutomationStepConfig>,
    /// The TSX module for an `email`, `message`, `handwritten_card` or `logic_branch` step. You can save incomplete drafts. To publish, export `example`, `load` and a default function. `example` is a preview object or a function that returns one. `load(input)` reads member data and returns an object with the same fields. For a sending step, `load` can also return `message.skip()` from `whop:message`. The default function receives the object and returns `message.send()` from `whop:message` or a branch name from `config.branches`. `message.exit()` is deprecated. To take members out of the automation, use a `logic_branch` step with a branch that has no steps. An `email` step sends its `subject`, its `react` element as the body and its `text` as the plain-text part. A `message` step sends its `text`. A `handwritten_card` step writes its `text` on the card, up to 500 characters with no emoji. The code can import `react` and `@react-email/components`. It reads the account through the `whop` client from `whop:message`, which can only read. That client holds every account-level `:read` permission that both the admin role and Whop AI hold, except `payout:account:read`, as listed for previewing a step. Setting it, or previewing the step, needs every one of those permissions. Up to 64,000 characters. `null` on a `wait`, and until it is written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_code: Option<String>,
}

impl UpdateAutomationStepsRequest {
    pub fn builder() -> UpdateAutomationStepsRequestBuilder {
        <UpdateAutomationStepsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAutomationStepsRequestBuilder {
    action_type: Option<UpdateAutomationStepsRequestActionType>,
    config: Option<AutomationStepConfig>,
    source_code: Option<String>,
}

impl UpdateAutomationStepsRequestBuilder {
    pub fn action_type(mut self, value: UpdateAutomationStepsRequestActionType) -> Self {
        self.action_type = Some(value);
        self
    }

    pub fn config(mut self, value: AutomationStepConfig) -> Self {
        self.config = Some(value);
        self
    }

    pub fn source_code(mut self, value: impl Into<String>) -> Self {
        self.source_code = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateAutomationStepsRequest`].
    pub fn build(self) -> Result<UpdateAutomationStepsRequest, BuildError> {
        Ok(UpdateAutomationStepsRequest {
            action_type: self.action_type,
            config: self.config,
            source_code: self.source_code,
        })
    }
}
