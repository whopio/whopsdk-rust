# Moving from 1.x to 2.x

2.x is generated from the current Whop API and changes the client's public API. The compiler finds
every call that needs to change; this page says what replaces each removed or reshaped one.

## Requirements

2.x needs Rust 1.88 or newer.

## Environments

`Environment` is an enum of the production and sandbox hosts instead of a single `Default` variant,
and each environment carries two URLs: the API, and the vault that operations taking raw card
details are posted to. Every request goes to the URL its operation is served on.

| 1.x | 2.x |
|---|---|
| `Environment::Default` | `Environment::production()` |
| no sandbox | `Environment::sandbox()` |
| `environment.url()`, a `&'static str` | `environment.url()` / `api_url()` / `vault_url()`, borrowed from the environment |

`Environment` is no longer `Copy`, `PartialEq` or `Eq`: clone it where you passed it by value.

```rust
use whop_sdk::prelude::*;

let client = ApiClientBuilder::default()
    .environment(Environment::sandbox())
    .token("<token>")
    .build()?;
```

A `base_url` you set yourself still takes every request, the vault-only operations included.

## New fields

`ClientConfig` has a new `environment` field and `RequestOptions` a new `additional_body_params`
field. A struct literal that lists every field no longer compiles; end it with `..Default::default()`.

## Removed resources

The API no longer serves these, so their clients are gone:

| 1.x | 2.x |
|---|---|
| `chat_channels`, `dm_channels`, `support_channels` | `channels`, with `kind` selecting community, private (one-to-one and group direct messages) or support channels |
| `dm_members` | `channel_members` |
| `ad_conversion_value_rules`, `leads`, `topups`, `partners.links` | none |

## Removed methods

| 1.x | 2.x |
|---|---|
| `ad_campaigns.retry_payment` | none |
| `ad_groups.estimate_reach`, `ad_groups.search_targeting_options` | none |
| `economic_intelligence.create` | none |
| `invoices.resend` | `invoices.send` |
| `invoices.mark_paid` | none |
| `partners.referred_users` | none |
| `social_accounts.lead_forms`, `social_accounts.posts` | none |

## Methods that take a request now

These take a request type for query parameters the API added, after the path parameters. Pass the
type's `Default` to send none:

- `accounts.me` (`AccountsMeQueryRequest`), `accounts.retrieve` (`AccountsRetrieveQueryRequest`)
- `messages.retrieve` (`MessagesRetrieveQueryRequest`)
- `partners.retrieve` (`PartnersRetrieveQueryRequest`)
- `payments.capture` (`CapturePaymentsRequest`), `payments.resume` (`ResumePaymentsRequest`),
  `payments.retrieve_status` (`PaymentsRetrieveStatusQueryRequest`)
- `payment_rules.list_fields` (`ListFieldsQueryRequest`)
- `resolution_center_cases.withdraw` (`WithdrawResolutionCenterCasesRequest`)
- `setup_intents.retrieve_status` (`SetupIntentsRetrieveStatusQueryRequest`)

## Renamed request types

| Method | 1.x | 2.x |
|---|---|---|
| `accounts.preferences.update` | `UpdatePreferencesRequest` | `UpdateAccountPreferencesRequest` |
| `users.preferences.update` | `UpdatePreferencesRequest` | `UpdateUserPreferencesRequest` |
| `users.me` | `MeQueryRequest` | `UsersMeQueryRequest` |
| `invoices.create` | `CreateInvoicesRequestBody` | `CreateInvoicesRequest` |
| `setup_intents.create` | `CreateSetupIntentsRequestBody` | `CreateSetupIntentsRequest` |
| `memberships.invite` | `InviteMembershipsRequestBody` | `InviteMembershipsRequest` |
| `social_accounts.create` | `CreateSocialAccountsRequest` | `CreateSocialAccountsRequestBody` |
| `transfers.create` | `CreateTransfersRequest` | `CreateTransfersRequestBody` |
| `verifications.create` | `CreateVerificationsRequestBody` | `CreateRequest`, which holds the body as `body` beside the `user_id` query parameter |

## Changed return types

| Method | 1.x | 2.x |
|---|---|---|
| `messages.create`, `messages.retrieve`, `messages.update` | `Message` | `ChatMessage` |
| `messages.delete` | `bool` | `()` |
| `invoices.delete` | `bool` | `DeleteInvoicesResponse` |
| `invoices.void`, `invoices.mark_uncollectible` | `bool` | `Invoice` |
| `setup_intents.create` | `CreateSetupIntentsResponse` | `SetupIntent` |
| `users.passkeys.challenge` | `ChallengePasskeysResponse` | `PasskeyChallenge` |

## Other type names

Request and response types are named after the API's schemas, and the types of removed operations
are gone. Where a name changed, the compiler names the type a method now takes or returns.

## New in 2.x

- Resources and methods for the operations the API added since 1.x.
- A `*_paginated` method beside every cursor-paginated list, which follows the cursor for you.
- Live reads: `watch` and `wait_for` on the reads the API streams (`whop_sdk::live`).
- `whop_sdk::oidc`, which trades a cloud provider's OIDC identity token for a Whop access token.
- Every request sends the API version the client's models describe.
