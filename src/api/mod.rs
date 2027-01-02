//! API client and types for the Whop API
//!
//! This module contains all the API definitions including request/response types
//! and client implementations for interacting with the API.
//!
//! ## Modules
//!
//! - [`resources`] - Service clients and endpoints
//! - [`types`] - Request, response, and model types

pub mod resources;
pub mod types;

pub use resources::{
    AccessTokensClient, AccountLinksClient, AccountsClient, AdCampaignsClient, AdGroupsClient,
    AdPixelsClient, AdsClient, AffiliatesClient, AiChatMessagesClient, AiChatsClient,
    ApiKeysClient, ApiLogsClient, AppBuildsClient, AppInstallationsClient, AppsClient,
    ArticlesClient, AudiencesClient, AuthorizedRolesClient, AuthorizedUsersClient,
    AutomationEnrollmentsClient, AutomationStepsClient, AutomationsClient, BountiesClient,
    BountySubmissionsClient, CardTransactionsClient, CardsClient, CashbackRulesClient,
    ChannelMembersClient, ChannelsClient, CheckoutConfigurationsClient, ClaimLinksClient,
    CompanyTokenTransactionsClient, ConfirmationTokensClient, CourseChaptersClient,
    CourseLessonInteractionsClient, CourseLessonsClient, CourseStudentsClient, CoursesClient,
    DepositsClient, DisputeAlertsClient, DisputesClient, DomainsClient, EconomicIntelligenceClient,
    EmailAddressesClient, EntriesClient, EventsClient, ExperiencesClient, ExperimentsClient,
    ExportsClient, ExternalAccountsClient, FeeMarkupsClient, FeedbackSubmissionsClient,
    FilesClient, FinancialActivityClient, FinancialReportsClient, FinancingApplicationsClient,
    ForumPostsClient, ForumsClient, IdentityProfilesClient, ImportsClient, InvoicesClient,
    LedgerAccountsClient, LedgersClient, LivestreamsClient, MailingAddressesClient, MediaClient,
    MembersClient, MembershipsClient, MessagesClient, NotificationsClient, OidcTrustsClient,
    PartnerReferralRequestsClient, PartnersClient, PaymentMethodDomainsClient,
    PaymentMethodTypesClient, PaymentMethodsClient, PaymentQuotesClient, PaymentRulesClient,
    PaymentsClient, PayoutAccountsClient, PayoutMethodsClient, PayoutsClient, PeopleClient,
    PermissionsClient, PlansClient, ProductAffiliatesClient, ProductsClient, PromoCodesClient,
    ReactionsClient, RecommendedActionsClient, RefundsClient, ResolutionCenterCasesClient,
    ReviewReportsClient, ReviewsClient, SearchClient, SetupIntentsClient, ShipmentsClient,
    SocialAccountsClient, StatsClient, SuspensionAppealsClient, SwapsClient, TeamMembersClient,
    TradesClient, TransfersClient, UsersClient, VariantsClient, VerificationsClient,
    WaitlistEntriesClient, WebhooksClient, Whop,
};
pub use types::*;
