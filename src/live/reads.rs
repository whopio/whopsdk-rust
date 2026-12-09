use crate::api::*;
use crate::RequestOptions;

use super::{LiveStream, WaitForError, WaitForOptions, WatchOptions};

impl crate::api::resources::stats::cohorts::CohortsClient {
    /// `build`'s answer now and each time it changes, until the stream closes for good, is
    /// stopped or is dropped.
    pub fn watch_build(
        &self,
        metric: &str,
        request: &StatsCohortsBuildQueryRequest,
        options: Option<RequestOptions>,
        live: WatchOptions,
    ) -> LiveStream<BuildCohortsResponse> {
        let metric = metric.to_owned();
        let request = request.to_owned();
        super::watch(
            &self.http_client,
            options,
            live,
            move |http_client, options| {
                let metric = metric.clone();
                let request = request.clone();
                async move {
                    let client = Self { http_client };
                    client.build(&metric, &request, options).await
                }
            },
        )
    }

    /// The first of `build`'s answers that `until` accepts, the current one included.
    // WaitForError::FailWhen carries the answer itself, so a large answer makes a large error.
    #[allow(clippy::result_large_err)]
    pub async fn wait_for_build(
        &self,
        metric: &str,
        request: &StatsCohortsBuildQueryRequest,
        options: Option<RequestOptions>,
        until: impl FnMut(&BuildCohortsResponse) -> bool,
        live: WaitForOptions<BuildCohortsResponse>,
    ) -> Result<BuildCohortsResponse, WaitForError<BuildCohortsResponse>> {
        let answers = self.watch_build(metric, request, options, live.watch);
        super::wait_for(answers, until, live.fail_when, live.timeout).await
    }
}

impl crate::api::resources::stats::reports::ReportsClient {
    /// `build`'s answer now and each time it changes, until the stream closes for good, is
    /// stopped or is dropped.
    pub fn watch_build(
        &self,
        metric: &str,
        request: &StatsReportsBuildQueryRequest,
        options: Option<RequestOptions>,
        live: WatchOptions,
    ) -> LiveStream<BuildReportsResponse> {
        let metric = metric.to_owned();
        let request = request.to_owned();
        super::watch(
            &self.http_client,
            options,
            live,
            move |http_client, options| {
                let metric = metric.clone();
                let request = request.clone();
                async move {
                    let client = Self { http_client };
                    client.build(&metric, &request, options).await
                }
            },
        )
    }

    /// The first of `build`'s answers that `until` accepts, the current one included.
    // WaitForError::FailWhen carries the answer itself, so a large answer makes a large error.
    #[allow(clippy::result_large_err)]
    pub async fn wait_for_build(
        &self,
        metric: &str,
        request: &StatsReportsBuildQueryRequest,
        options: Option<RequestOptions>,
        until: impl FnMut(&BuildReportsResponse) -> bool,
        live: WaitForOptions<BuildReportsResponse>,
    ) -> Result<BuildReportsResponse, WaitForError<BuildReportsResponse>> {
        let answers = self.watch_build(metric, request, options, live.watch);
        super::wait_for(answers, until, live.fail_when, live.timeout).await
    }
}

impl crate::api::resources::stats::reports::ReportsClient {
    /// `platform_trends`'s answer now and each time it changes, until the stream closes for good, is
    /// stopped or is dropped.
    pub fn watch_platform_trends(
        &self,
        request: &PlatformTrendsQueryRequest,
        options: Option<RequestOptions>,
        live: WatchOptions,
    ) -> LiveStream<PlatformTrendsReportsResponse> {
        let request = request.to_owned();
        super::watch(
            &self.http_client,
            options,
            live,
            move |http_client, options| {
                let request = request.clone();
                async move {
                    let client = Self { http_client };
                    client.platform_trends(&request, options).await
                }
            },
        )
    }

    /// The first of `platform_trends`'s answers that `until` accepts, the current one included.
    // WaitForError::FailWhen carries the answer itself, so a large answer makes a large error.
    #[allow(clippy::result_large_err)]
    pub async fn wait_for_platform_trends(
        &self,
        request: &PlatformTrendsQueryRequest,
        options: Option<RequestOptions>,
        until: impl FnMut(&PlatformTrendsReportsResponse) -> bool,
        live: WaitForOptions<PlatformTrendsReportsResponse>,
    ) -> Result<PlatformTrendsReportsResponse, WaitForError<PlatformTrendsReportsResponse>> {
        let answers = self.watch_platform_trends(request, options, live.watch);
        super::wait_for(answers, until, live.fail_when, live.timeout).await
    }
}

impl crate::api::resources::stats::time_series::TimeSeriesClient {
    /// `build`'s answer now and each time it changes, until the stream closes for good, is
    /// stopped or is dropped.
    pub fn watch_build(
        &self,
        metric: &str,
        request: &StatsTimeSeriesBuildQueryRequest,
        options: Option<RequestOptions>,
        live: WatchOptions,
    ) -> LiveStream<BuildTimeSeriesResponse> {
        let metric = metric.to_owned();
        let request = request.to_owned();
        super::watch(
            &self.http_client,
            options,
            live,
            move |http_client, options| {
                let metric = metric.clone();
                let request = request.clone();
                async move {
                    let client = Self { http_client };
                    client.build(&metric, &request, options).await
                }
            },
        )
    }

    /// The first of `build`'s answers that `until` accepts, the current one included.
    // WaitForError::FailWhen carries the answer itself, so a large answer makes a large error.
    #[allow(clippy::result_large_err)]
    pub async fn wait_for_build(
        &self,
        metric: &str,
        request: &StatsTimeSeriesBuildQueryRequest,
        options: Option<RequestOptions>,
        until: impl FnMut(&BuildTimeSeriesResponse) -> bool,
        live: WaitForOptions<BuildTimeSeriesResponse>,
    ) -> Result<BuildTimeSeriesResponse, WaitForError<BuildTimeSeriesResponse>> {
        let answers = self.watch_build(metric, request, options, live.watch);
        super::wait_for(answers, until, live.fail_when, live.timeout).await
    }
}

impl crate::api::resources::stats::time_series::TimeSeriesClient {
    /// `retrieve`'s answer now and each time it changes, until the stream closes for good, is
    /// stopped or is dropped.
    pub fn watch(
        &self,
        metric: &str,
        request: &StatsTimeSeriesRetrieveQueryRequest,
        options: Option<RequestOptions>,
        live: WatchOptions,
    ) -> LiveStream<RetrieveTimeSeriesResponse> {
        let metric = metric.to_owned();
        let request = request.to_owned();
        super::watch(
            &self.http_client,
            options,
            live,
            move |http_client, options| {
                let metric = metric.clone();
                let request = request.clone();
                async move {
                    let client = Self { http_client };
                    client.retrieve(&metric, &request, options).await
                }
            },
        )
    }

    /// The first of `retrieve`'s answers that `until` accepts, the current one included.
    // WaitForError::FailWhen carries the answer itself, so a large answer makes a large error.
    #[allow(clippy::result_large_err)]
    pub async fn wait_for(
        &self,
        metric: &str,
        request: &StatsTimeSeriesRetrieveQueryRequest,
        options: Option<RequestOptions>,
        until: impl FnMut(&RetrieveTimeSeriesResponse) -> bool,
        live: WaitForOptions<RetrieveTimeSeriesResponse>,
    ) -> Result<RetrieveTimeSeriesResponse, WaitForError<RetrieveTimeSeriesResponse>> {
        let answers = self.watch(metric, request, options, live.watch);
        super::wait_for(answers, until, live.fail_when, live.timeout).await
    }
}
