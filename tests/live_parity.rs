//! Each live read's `watch` and `wait_for` take exactly the read's parameters, then their own
//! options, and `watch` sends exactly the request the read sends, with
//! `Accept: text/event-stream` and the JSON Patch preference. The read and its `watch` each send
//! once to one recording server, with a sample for every parameter the read takes.

mod common;

use std::future::Future;

use futures::StreamExt;
use whop_sdk::api::*;
use whop_sdk::live::{LiveStream, WaitForError, WaitForOptions, WatchOptions};
use whop_sdk::{ApiClientBuilder, ApiError, RequestOptions};

#[test]
fn stats_cohorts_build_watch_takes_exactly_the_reads_parameters() {
    fn same<'a, F, T>(
        _read: fn(
            &'a whop_sdk::api::resources::stats::cohorts::CohortsClient,
            &'a str,
            &'a StatsCohortsBuildQueryRequest,
            Option<RequestOptions>,
        ) -> F,
        _watch: fn(
            &'a whop_sdk::api::resources::stats::cohorts::CohortsClient,
            &'a str,
            &'a StatsCohortsBuildQueryRequest,
            Option<RequestOptions>,
            WatchOptions,
        ) -> LiveStream<T>,
    ) where
        F: Future<Output = Result<T, ApiError>>,
    {
    }
    same(
        whop_sdk::api::resources::stats::cohorts::CohortsClient::build,
        whop_sdk::api::resources::stats::cohorts::CohortsClient::watch_build,
    );
}

#[allow(dead_code, clippy::result_large_err)]
async fn stats_cohorts_build_wait_for_takes_the_reads_parameters(
    client: &whop_sdk::api::resources::stats::cohorts::CohortsClient,
    metric: String,
    request: StatsCohortsBuildQueryRequest,
    options: Option<RequestOptions>,
) -> Result<BuildCohortsResponse, WaitForError<BuildCohortsResponse>> {
    let _: Result<BuildCohortsResponse, ApiError> =
        client.build(&metric, &request, options.clone()).await;
    client
        .wait_for_build(
            &metric,
            &request,
            options,
            |_| true,
            WaitForOptions::default(),
        )
        .await
}

#[tokio::test]
async fn stats_cohorts_build_watch_sends_the_request_its_read_sends() {
    let server = common::Server::start(vec![
        common::Reply::status(
            404,
            r#"{"error":{"message":"recorded"}}"#
        );
        2
    ])
    .await;
    let whop = ApiClientBuilder::new(server.url())
        .token("t")
        .max_retries(0)
        .build()
        .unwrap();
    let client = &whop.stats.cohorts;
    let metric: String = "metric 1/2".to_string();
    let request: StatsCohortsBuildQueryRequest = serde_json::from_str(r#"{"additional_metrics":"additional_metrics 1/2","mode":"global","account_id":"account_id 1/2","user_id":"user_id 1/2","period":"period 1/2","from":"from 1/2","to":"to 1/2","anchor":"anchor 1/2","interval":"day","ages":"ages 1/2"}"#).unwrap();
    let options = Some(
        RequestOptions::new()
            .additional_header("X-Sample", "a/b")
            .additional_query_param("sample", "a b/c"),
    );

    let read = client.build(&metric, &request, options.clone()).await;
    let watched = client
        .watch_build(&metric, &request, options, WatchOptions::default())
        .next()
        .await;

    assert!(
        matches!(read, Err(ApiError::NotFoundError { .. })),
        "{read:?}"
    );
    assert!(matches!(watched, Some(Err(_))), "{watched:?}");
    let requests = server.requests();
    let [read, watched] = requests.as_slice() else {
        panic!("{requests:?}");
    };
    assert_eq!(
        (&watched.method, &watched.target),
        (&read.method, &read.target)
    );
    assert_eq!(
        watched.headers_except(&["accept", "prefer"]),
        read.headers_except(&["accept", "prefer"])
    );
    assert_eq!(watched.header("accept"), Some("text/event-stream"));
    assert_eq!(
        watched.header("prefer"),
        Some(r#"stream-patch="application/json-patch+json""#)
    );
    assert_eq!(read.header("prefer"), None);
}

#[test]
fn stats_reports_build_watch_takes_exactly_the_reads_parameters() {
    fn same<'a, F, T>(
        _read: fn(
            &'a whop_sdk::api::resources::stats::reports::ReportsClient,
            &'a str,
            &'a StatsReportsBuildQueryRequest,
            Option<RequestOptions>,
        ) -> F,
        _watch: fn(
            &'a whop_sdk::api::resources::stats::reports::ReportsClient,
            &'a str,
            &'a StatsReportsBuildQueryRequest,
            Option<RequestOptions>,
            WatchOptions,
        ) -> LiveStream<T>,
    ) where
        F: Future<Output = Result<T, ApiError>>,
    {
    }
    same(
        whop_sdk::api::resources::stats::reports::ReportsClient::build,
        whop_sdk::api::resources::stats::reports::ReportsClient::watch_build,
    );
}

#[allow(dead_code, clippy::result_large_err)]
async fn stats_reports_build_wait_for_takes_the_reads_parameters(
    client: &whop_sdk::api::resources::stats::reports::ReportsClient,
    metric: String,
    request: StatsReportsBuildQueryRequest,
    options: Option<RequestOptions>,
) -> Result<BuildReportsResponse, WaitForError<BuildReportsResponse>> {
    let _: Result<BuildReportsResponse, ApiError> =
        client.build(&metric, &request, options.clone()).await;
    client
        .wait_for_build(
            &metric,
            &request,
            options,
            |_| true,
            WaitForOptions::default(),
        )
        .await
}

#[tokio::test]
async fn stats_reports_build_watch_sends_the_request_its_read_sends() {
    let server = common::Server::start(vec![
        common::Reply::status(
            404,
            r#"{"error":{"message":"recorded"}}"#
        );
        2
    ])
    .await;
    let whop = ApiClientBuilder::new(server.url())
        .token("t")
        .max_retries(0)
        .build()
        .unwrap();
    let client = &whop.stats.reports;
    let metric: String = "metric 1/2".to_string();
    let request: StatsReportsBuildQueryRequest = serde_json::from_str(r#"{"additional_metrics":"additional_metrics 1/2","mode":"global","account_id":"account_id 1/2","account_ids":"account_ids 1/2","user_id":"user_id 1/2","period":"period 1/2","from":"from 1/2","to":"to 1/2","compare_to":"previous_period","breakdown_by":"breakdown_by 1/2","breakdown_limit":7,"window":"window 1/2","aggregation":"sum","interval":"interval 1/2","order":"order 1/2","direction":"desc","first":7,"after":"after 1/2"}"#).unwrap();
    let options = Some(
        RequestOptions::new()
            .additional_header("X-Sample", "a/b")
            .additional_query_param("sample", "a b/c"),
    );

    let read = client.build(&metric, &request, options.clone()).await;
    let watched = client
        .watch_build(&metric, &request, options, WatchOptions::default())
        .next()
        .await;

    assert!(
        matches!(read, Err(ApiError::NotFoundError { .. })),
        "{read:?}"
    );
    assert!(matches!(watched, Some(Err(_))), "{watched:?}");
    let requests = server.requests();
    let [read, watched] = requests.as_slice() else {
        panic!("{requests:?}");
    };
    assert_eq!(
        (&watched.method, &watched.target),
        (&read.method, &read.target)
    );
    assert_eq!(
        watched.headers_except(&["accept", "prefer"]),
        read.headers_except(&["accept", "prefer"])
    );
    assert_eq!(watched.header("accept"), Some("text/event-stream"));
    assert_eq!(
        watched.header("prefer"),
        Some(r#"stream-patch="application/json-patch+json""#)
    );
    assert_eq!(read.header("prefer"), None);
}

#[test]
fn stats_reports_platform_trends_watch_takes_exactly_the_reads_parameters() {
    fn same<'a, F, T>(
        _read: fn(
            &'a whop_sdk::api::resources::stats::reports::ReportsClient,
            &'a PlatformTrendsQueryRequest,
            Option<RequestOptions>,
        ) -> F,
        _watch: fn(
            &'a whop_sdk::api::resources::stats::reports::ReportsClient,
            &'a PlatformTrendsQueryRequest,
            Option<RequestOptions>,
            WatchOptions,
        ) -> LiveStream<T>,
    ) where
        F: Future<Output = Result<T, ApiError>>,
    {
    }
    same(
        whop_sdk::api::resources::stats::reports::ReportsClient::platform_trends,
        whop_sdk::api::resources::stats::reports::ReportsClient::watch_platform_trends,
    );
}

#[allow(dead_code, clippy::result_large_err)]
async fn stats_reports_platform_trends_wait_for_takes_the_reads_parameters(
    client: &whop_sdk::api::resources::stats::reports::ReportsClient,
    request: PlatformTrendsQueryRequest,
    options: Option<RequestOptions>,
) -> Result<PlatformTrendsReportsResponse, WaitForError<PlatformTrendsReportsResponse>> {
    let _: Result<PlatformTrendsReportsResponse, ApiError> =
        client.platform_trends(&request, options.clone()).await;
    client
        .wait_for_platform_trends(&request, options, |_| true, WaitForOptions::default())
        .await
}

#[tokio::test]
async fn stats_reports_platform_trends_watch_sends_the_request_its_read_sends() {
    let server = common::Server::start(vec![
        common::Reply::status(
            404,
            r#"{"error":{"message":"recorded"}}"#
        );
        2
    ])
    .await;
    let whop = ApiClientBuilder::new(server.url())
        .token("t")
        .max_retries(0)
        .build()
        .unwrap();
    let client = &whop.stats.reports;
    let request: PlatformTrendsQueryRequest = serde_json::from_str(r#"{"breakdown_by":"business_type","columns":"columns 1/2","windows":"windows 1/2","time_zone":"time_zone 1/2","order":"gross_revenue","direction":"asc","convert_to":"convert_to 1/2","business_type":"business_type 1/2","industry_type":"industry_type 1/2","product_category":"product_category 1/2","account_country":"account_country 1/2","customer_country":"customer_country 1/2","blueprint":"blueprint 1/2","first":7,"after":"after 1/2","mode":"global"}"#).unwrap();
    let options = Some(
        RequestOptions::new()
            .additional_header("X-Sample", "a/b")
            .additional_query_param("sample", "a b/c"),
    );

    let read = client.platform_trends(&request, options.clone()).await;
    let watched = client
        .watch_platform_trends(&request, options, WatchOptions::default())
        .next()
        .await;

    assert!(
        matches!(read, Err(ApiError::NotFoundError { .. })),
        "{read:?}"
    );
    assert!(matches!(watched, Some(Err(_))), "{watched:?}");
    let requests = server.requests();
    let [read, watched] = requests.as_slice() else {
        panic!("{requests:?}");
    };
    assert_eq!(
        (&watched.method, &watched.target),
        (&read.method, &read.target)
    );
    assert_eq!(
        watched.headers_except(&["accept", "prefer"]),
        read.headers_except(&["accept", "prefer"])
    );
    assert_eq!(watched.header("accept"), Some("text/event-stream"));
    assert_eq!(
        watched.header("prefer"),
        Some(r#"stream-patch="application/json-patch+json""#)
    );
    assert_eq!(read.header("prefer"), None);
}

#[test]
fn stats_time_series_build_watch_takes_exactly_the_reads_parameters() {
    fn same<'a, F, T>(
        _read: fn(
            &'a whop_sdk::api::resources::stats::time_series::TimeSeriesClient,
            &'a str,
            &'a StatsTimeSeriesBuildQueryRequest,
            Option<RequestOptions>,
        ) -> F,
        _watch: fn(
            &'a whop_sdk::api::resources::stats::time_series::TimeSeriesClient,
            &'a str,
            &'a StatsTimeSeriesBuildQueryRequest,
            Option<RequestOptions>,
            WatchOptions,
        ) -> LiveStream<T>,
    ) where
        F: Future<Output = Result<T, ApiError>>,
    {
    }
    same(
        whop_sdk::api::resources::stats::time_series::TimeSeriesClient::build,
        whop_sdk::api::resources::stats::time_series::TimeSeriesClient::watch_build,
    );
}

#[allow(dead_code, clippy::result_large_err)]
async fn stats_time_series_build_wait_for_takes_the_reads_parameters(
    client: &whop_sdk::api::resources::stats::time_series::TimeSeriesClient,
    metric: String,
    request: StatsTimeSeriesBuildQueryRequest,
    options: Option<RequestOptions>,
) -> Result<BuildTimeSeriesResponse, WaitForError<BuildTimeSeriesResponse>> {
    let _: Result<BuildTimeSeriesResponse, ApiError> =
        client.build(&metric, &request, options.clone()).await;
    client
        .wait_for_build(
            &metric,
            &request,
            options,
            |_| true,
            WaitForOptions::default(),
        )
        .await
}

#[tokio::test]
async fn stats_time_series_build_watch_sends_the_request_its_read_sends() {
    let server = common::Server::start(vec![
        common::Reply::status(
            404,
            r#"{"error":{"message":"recorded"}}"#
        );
        2
    ])
    .await;
    let whop = ApiClientBuilder::new(server.url())
        .token("t")
        .max_retries(0)
        .build()
        .unwrap();
    let client = &whop.stats.time_series;
    let metric: String = "metric 1/2".to_string();
    let request: StatsTimeSeriesBuildQueryRequest = serde_json::from_str(r#"{"additional_metrics":"additional_metrics 1/2","mode":"global","account_id":"account_id 1/2","account_ids":"account_ids 1/2","user_id":"user_id 1/2","period":"period 1/2","from":"from 1/2","to":"to 1/2","compare_to":"previous_period","breakdown_by":"breakdown_by 1/2","breakdown_limit":7,"window":"window 1/2","interval":"hour"}"#).unwrap();
    let options = Some(
        RequestOptions::new()
            .additional_header("X-Sample", "a/b")
            .additional_query_param("sample", "a b/c"),
    );

    let read = client.build(&metric, &request, options.clone()).await;
    let watched = client
        .watch_build(&metric, &request, options, WatchOptions::default())
        .next()
        .await;

    assert!(
        matches!(read, Err(ApiError::NotFoundError { .. })),
        "{read:?}"
    );
    assert!(matches!(watched, Some(Err(_))), "{watched:?}");
    let requests = server.requests();
    let [read, watched] = requests.as_slice() else {
        panic!("{requests:?}");
    };
    assert_eq!(
        (&watched.method, &watched.target),
        (&read.method, &read.target)
    );
    assert_eq!(
        watched.headers_except(&["accept", "prefer"]),
        read.headers_except(&["accept", "prefer"])
    );
    assert_eq!(watched.header("accept"), Some("text/event-stream"));
    assert_eq!(
        watched.header("prefer"),
        Some(r#"stream-patch="application/json-patch+json""#)
    );
    assert_eq!(read.header("prefer"), None);
}

#[test]
fn stats_time_series_retrieve_watch_takes_exactly_the_reads_parameters() {
    fn same<'a, F, T>(
        _read: fn(
            &'a whop_sdk::api::resources::stats::time_series::TimeSeriesClient,
            &'a str,
            &'a StatsTimeSeriesRetrieveQueryRequest,
            Option<RequestOptions>,
        ) -> F,
        _watch: fn(
            &'a whop_sdk::api::resources::stats::time_series::TimeSeriesClient,
            &'a str,
            &'a StatsTimeSeriesRetrieveQueryRequest,
            Option<RequestOptions>,
            WatchOptions,
        ) -> LiveStream<T>,
    ) where
        F: Future<Output = Result<T, ApiError>>,
    {
    }
    same(
        whop_sdk::api::resources::stats::time_series::TimeSeriesClient::retrieve,
        whop_sdk::api::resources::stats::time_series::TimeSeriesClient::watch,
    );
}

#[allow(dead_code, clippy::result_large_err)]
async fn stats_time_series_retrieve_wait_for_takes_the_reads_parameters(
    client: &whop_sdk::api::resources::stats::time_series::TimeSeriesClient,
    metric: String,
    request: StatsTimeSeriesRetrieveQueryRequest,
    options: Option<RequestOptions>,
) -> Result<RetrieveTimeSeriesResponse, WaitForError<RetrieveTimeSeriesResponse>> {
    let _: Result<RetrieveTimeSeriesResponse, ApiError> =
        client.retrieve(&metric, &request, options.clone()).await;
    client
        .wait_for(
            &metric,
            &request,
            options,
            |_| true,
            WaitForOptions::default(),
        )
        .await
}

#[tokio::test]
async fn stats_time_series_retrieve_watch_sends_the_request_its_read_sends() {
    let server = common::Server::start(vec![
        common::Reply::status(
            404,
            r#"{"error":{"message":"recorded"}}"#
        );
        2
    ])
    .await;
    let whop = ApiClientBuilder::new(server.url())
        .token("t")
        .max_retries(0)
        .build()
        .unwrap();
    let client = &whop.stats.time_series;
    let metric: String = "metric 1/2".to_string();
    let request: StatsTimeSeriesRetrieveQueryRequest = serde_json::from_str(r#"{"account_id":"account_id 1/2","user_id":"user_id 1/2","from":"from 1/2","to":"to 1/2","interval":"minute","breakdown_by":"breakdown_by 1/2","convert_to":"convert_to 1/2","currency":"currency 1/2","time_zone":"time_zone 1/2","payment_method":"payment_method 1/2","card_network":"card_network 1/2","dispute_reason":"dispute_reason 1/2","source":"source 1/2","hostname":"hostname 1/2","page":"page 1/2","device_type":"device_type 1/2","country_code":"country_code 1/2","event_name":"event_name 1/2","event_type":"page_view","custom_name":"custom_name 1/2","segment":"segment 1/2","category":"category 1/2","merchant":"merchant 1/2","fee_type":"fee_type 1/2","product":"product 1/2","status":"status 1/2","access_level":"access_level 1/2","most_recent_action":"most_recent_action 1/2","referred_user_id":"referred_user_id 1/2","ad_campaign_ids":["ad_campaign_ids 1/2","ad_campaign_ids 1/2"],"ad_group_ids":["ad_group_ids 1/2","ad_group_ids 1/2"],"ad_ids":["ad_ids 1/2","ad_ids 1/2"],"snapshot_window":"7d","event":"event 1/2","business_type":"business_type 1/2","industry_type":"industry_type 1/2","product_category":"product_category 1/2","account_country":"account_country 1/2","issuer":"issuer 1/2","webhook_id":"webhook_id 1/2","conversion_window":"conversion_window 1/2","mature_only":true,"compare_to":"compare_to 1/2","confidence_level":1.5,"contactable":true,"has_purchased":true,"first_seen_after":"2026-11-21T12:30:00Z","first_seen_before":"2026-11-21T12:30:00Z","last_seen_after":"2026-11-21T12:30:00Z","last_seen_before":"2026-11-21T12:30:00Z","first_seen_within_days":7,"last_seen_within_days":7,"known":true,"has_email":true,"has_phone":true,"ltv_gt":1.5,"ltv_gte":1.5,"ltv_lt":1.5,"ltv_lte":1.5,"aov_gt":1.5,"aov_gte":1.5,"aov_lt":1.5,"aov_lte":1.5,"purchase_count_gt":1.5,"purchase_count_gte":1.5,"purchase_count_lt":1.5,"purchase_count_lte":1.5,"event_count_gt":1.5,"event_count_gte":1.5,"event_count_lt":1.5,"event_count_lte":1.5,"referring_account_id":"referring_account_id 1/2","team_lead_id":"team_lead_id 1/2","activity":"all","earning_partner_id":"earning_partner_id 1/2","first_sale_after":"first_sale_after 1/2","first_sale_before":"first_sale_before 1/2","income_source":"income_source 1/2","breakdown_limit":7,"mode":"global","account_ids":["account_ids 1/2","account_ids 1/2"],"runner_ids":["runner_ids 1/2","runner_ids 1/2"]}"#).unwrap();
    let options = Some(
        RequestOptions::new()
            .additional_header("X-Sample", "a/b")
            .additional_query_param("sample", "a b/c"),
    );

    let read = client.retrieve(&metric, &request, options.clone()).await;
    let watched = client
        .watch(&metric, &request, options, WatchOptions::default())
        .next()
        .await;

    assert!(
        matches!(read, Err(ApiError::NotFoundError { .. })),
        "{read:?}"
    );
    assert!(matches!(watched, Some(Err(_))), "{watched:?}");
    let requests = server.requests();
    let [read, watched] = requests.as_slice() else {
        panic!("{requests:?}");
    };
    assert_eq!(
        (&watched.method, &watched.target),
        (&read.method, &read.target)
    );
    assert_eq!(
        watched.headers_except(&["accept", "prefer"]),
        read.headers_except(&["accept", "prefer"])
    );
    assert_eq!(watched.header("accept"), Some("text/event-stream"));
    assert_eq!(
        watched.header("prefer"),
        Some(r#"stream-patch="application/json-patch+json""#)
    );
    assert_eq!(read.header("prefer"), None);
}
