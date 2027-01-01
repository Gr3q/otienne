use std::collections::HashSet;
use std::time::{Duration, Instant};

use http::StatusCode;
use indexmap::IndexMap;
use otium_reader_core::{
    ArticleState, ArticleSummary, BackendError, BackendErrorCategory, ReadingState, RefreshFailure,
    RefreshOutcome, Source,
};
use reqwest::Url;
use reqwest::header::RETRY_AFTER;

use crate::generated as wire;
use crate::{
    ArticleStateChange, DeltaAccumulator, DeltaResult, RemoteCapabilities, SourceRemoval,
    SubscriptionsFetch,
};

const SERVICE_ROOT: &str = "api/misc.php/Otium/v1";
const REFRESH_PAGE: i64 = 200;
const REFRESH_POLL_INTERVAL: Duration = Duration::from_millis(250);
const REFRESH_MAX_WAIT: Duration = Duration::from_secs(120);

enum ApiOutcome<Value> {
    Success(Value),
    NotModified,
}

#[derive(Debug)]
pub(crate) struct RefreshCallError {
    pub(crate) error: BackendError,
    pub(crate) clear_pending_key: bool,
}

impl RefreshCallError {
    fn retryable(error: BackendError) -> Self {
        Self {
            error,
            clear_pending_key: false,
        }
    }

    fn terminal(error: BackendError) -> Self {
        Self {
            error,
            clear_pending_key: true,
        }
    }
}

trait ApiFailure {
    fn into_backend_error(self, status: StatusCode) -> BackendError;
}

impl ApiFailure for wire::WithHeaders<wire::ETagAndRetryAfterHeaders, Option<wire::Problem>> {
    fn into_backend_error(self, status: StatusCode) -> BackendError {
        problem_backend_error(status, self.headers.retry_after, self.body.as_ref())
    }
}

impl ApiFailure for wire::WithHeaders<wire::RetryAfterHeaders, wire::Problem> {
    fn into_backend_error(self, status: StatusCode) -> BackendError {
        problem_backend_error(status, self.headers.retry_after, Some(&self.body))
    }
}

pub(crate) struct OtiumClient {
    inner: wire::OtiumWireClient,
}

impl OtiumClient {
    pub(crate) fn new(
        base_url: &str,
        token: &str,
        http_client: reqwest::Client,
    ) -> Result<Self, BackendError> {
        let root = v1_base_url(base_url)?;
        let inner = wire::OtiumWireClient::with_client(root.as_str(), http_client)
            .map_err(|_| BackendError::new(BackendErrorCategory::Unreachable))?
            .with_bearer_auth(token);
        Ok(Self { inner })
    }

    fn endpoint(&self, segments: &[&str]) -> Result<Url, BackendError> {
        let mut url = self.inner.base_url.clone();
        {
            let mut path = url.path_segments_mut().map_err(|()| internal())?;
            for segment in segments {
                path.push(segment);
            }
        }
        Ok(url)
    }

    pub(crate) async fn capabilities(&self) -> Result<RemoteCapabilities, BackendError> {
        let request = wire::GetCapabilitiesRequest {
            header: wire::GetCapabilitiesRequestHeader {
                if_none_match: None,
            },
        };
        let response = self
            .inner
            .get_capabilities(request)
            .await
            .map_err(|error| map_anyhow_error(&error))?;
        let page = match classify_api_response(response).await? {
            ApiOutcome::Success(page) => page,
            ApiOutcome::NotModified => return Err(internal()),
        };
        Ok(RemoteCapabilities {
            delta_sync: page
                .body
                .capabilities
                .delta_sync
                .is_some_and(|capability| capability.available),
        })
    }

    pub(crate) async fn subscriptions(
        &self,
        if_none_match: Option<&str>,
    ) -> Result<SubscriptionsFetch, BackendError> {
        let endpoint = self.endpoint(&["subscriptions"])?;
        let mut sources = Vec::new();
        let mut seen_links = HashSet::new();
        let mut cursor: Option<String> = None;
        let mut first = true;
        let mut page_count = 0_usize;
        let mut had_next = false;
        let mut response_etag = None;

        loop {
            let request = wire::ListSubscriptionsRequest {
                query: wire::ListSubscriptionsRequestQuery {
                    limit: Some(REFRESH_PAGE),
                    cursor: cursor.take(),
                },
                header: wire::ListSubscriptionsRequestHeader {
                    if_none_match: if first {
                        if_none_match.map(ToString::to_string)
                    } else {
                        None
                    },
                },
            };
            let response = self
                .inner
                .list_subscriptions(request)
                .await
                .map_err(|error| map_anyhow_error(&error))?;
            let page = match classify_api_response(response).await? {
                ApiOutcome::Success(page) => page,
                ApiOutcome::NotModified => {
                    if first && if_none_match.is_some() {
                        return Ok(SubscriptionsFetch::NotModified);
                    }
                    return Err(internal());
                }
            };
            if first {
                response_etag = page.headers.etag;
            }
            sources.extend(page.body.items.into_iter().map(map_source));
            page_count += 1;
            let next = page.body.links.and_then(|links| links.next);
            let Some(link) = next else {
                break;
            };
            had_next = true;
            let next_url = resolve_next_link(&endpoint, &link)?;
            if !seen_links.insert(next_url.clone()) {
                break;
            }
            cursor = Some(extract_cursor(&next_url)?);
            first = false;
        }

        let etag = if page_count == 1 && !had_next {
            response_etag
        } else {
            None
        };
        Ok(SubscriptionsFetch::Full { sources, etag })
    }

    pub(crate) async fn articles(&self) -> Result<Vec<ArticleSummary>, BackendError> {
        let endpoint = self.endpoint(&["articles"])?;
        let mut articles = Vec::new();
        let mut seen_links = HashSet::new();
        let mut cursor: Option<String> = None;

        loop {
            let request = wire::ListArticlesRequest {
                query: wire::ListArticlesRequestQuery {
                    view: Some(wire::ListArticlesRequestQueryView::Feed),
                    source_id: None,
                    show_read: Some(true),
                    limit: Some(REFRESH_PAGE),
                    cursor: cursor.take(),
                    fields: None,
                },
                header: wire::ListArticlesRequestHeader {
                    if_none_match: None,
                },
            };
            let response = self
                .inner
                .list_articles(request)
                .await
                .map_err(|error| map_anyhow_error(&error))?;
            let page = match classify_api_response(response).await? {
                ApiOutcome::Success(page) => page.body,
                ApiOutcome::NotModified => return Err(internal()),
            };
            for item in page.items {
                articles.push(map_article_summary(item)?);
            }
            let next = page.links.and_then(|links| links.next);
            let Some(link) = next else {
                break;
            };
            let next_url = resolve_next_link(&endpoint, &link)?;
            if !seen_links.insert(next_url.clone()) {
                break;
            }
            cursor = Some(extract_cursor(&next_url)?);
        }
        Ok(articles)
    }

    pub(crate) async fn baseline_token(&self) -> Result<Option<String>, BackendError> {
        let request = wire::GetChangesRequest {
            query: wire::GetChangesRequestQuery {
                since: None,
                types: None,
                limit: None,
                cursor: None,
            },
            header: wire::GetChangesRequestHeader {
                if_none_match: None,
            },
        };
        let response = self
            .inner
            .get_changes(request)
            .await
            .map_err(|error| map_anyhow_error(&error))?;
        match classify_api_response(response).await {
            Ok(ApiOutcome::Success(page)) => Ok(page.body.next_token),
            Ok(ApiOutcome::NotModified) => Err(internal()),
            Err(error)
                if matches!(
                    error.category,
                    BackendErrorCategory::NotFound
                        | BackendErrorCategory::Unsupported
                        | BackendErrorCategory::Conflict
                ) =>
            {
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }

    pub(crate) async fn changes(&self, since: &str) -> Result<DeltaResult, BackendError> {
        let endpoint = self.endpoint(&["changes"])?;
        let mut seen_links = HashSet::new();
        let mut accumulator = DeltaAccumulator::default();
        let mut cursor: Option<String> = None;
        let mut first = true;

        let next_token = loop {
            let query = if first {
                wire::GetChangesRequestQuery {
                    since: Some(since.to_string()),
                    types: Some(vec![
                        wire::GetChangesRequestQueryType::Subscriptions,
                        wire::GetChangesRequestQueryType::Content,
                        wire::GetChangesRequestQueryType::State,
                    ]),
                    limit: Some(REFRESH_PAGE),
                    cursor: None,
                }
            } else {
                wire::GetChangesRequestQuery {
                    since: None,
                    types: None,
                    limit: None,
                    cursor: cursor.take(),
                }
            };
            let request = wire::GetChangesRequest {
                query,
                header: wire::GetChangesRequestHeader {
                    if_none_match: None,
                },
            };
            let response = self
                .inner
                .get_changes(request)
                .await
                .map_err(|error| map_anyhow_error(&error))?;
            let page = match classify_api_response(response).await? {
                ApiOutcome::Success(page) => page.body,
                ApiOutcome::NotModified => return Err(internal()),
            };
            accumulate_changes(&mut accumulator, page.changes)?;
            let next = page.links.and_then(|links| links.next);
            let Some(link) = next else {
                break page.next_token.ok_or_else(internal)?;
            };
            let next_url = resolve_next_link(&endpoint, &link)?;
            if !seen_links.insert(next_url.clone()) {
                return Err(internal());
            }
            cursor = Some(extract_cursor(&next_url)?);
            first = false;
        };

        Ok(DeltaResult {
            accumulator,
            next_token,
        })
    }

    #[cfg(test)]
    pub(crate) async fn refresh(
        &self,
        idempotency_key: &str,
    ) -> Result<RefreshOutcome, BackendError> {
        self.refresh_with_outcome(idempotency_key)
            .await
            .map_err(|failure| failure.error)
    }

    pub(crate) async fn refresh_with_outcome(
        &self,
        idempotency_key: &str,
    ) -> Result<RefreshOutcome, RefreshCallError> {
        let request = wire::StartRefreshRequest {
            header: wire::StartRefreshRequestHeader {
                idempotency_key: Some(idempotency_key.to_string()),
            },
            body: Some(wire::RefreshRequest { source_ids: None }),
        };
        let response = self
            .inner
            .start_refresh(request)
            .await
            .map_err(|error| RefreshCallError::retryable(map_anyhow_error(&error)))?;
        let outcome = match classify_api_response(response).await {
            Ok(ApiOutcome::Success(outcome)) => outcome,
            Ok(ApiOutcome::NotModified) => {
                return Err(RefreshCallError::retryable(internal()));
            }
            Err(error) => return Err(RefreshCallError::retryable(error)),
        };
        match outcome.body {
            wire::RefreshAcceptedOrRefreshOutcome::RefreshOutcome(outcome) => {
                Ok(refresh_outcome(outcome))
            }
            wire::RefreshAcceptedOrRefreshOutcome::RefreshAccepted(accepted) => {
                let refresh_url = self
                    .endpoint(&["refresh"])
                    .map_err(RefreshCallError::retryable)?;
                let status_url = self
                    .endpoint(&["refresh", &accepted.job_id])
                    .map_err(RefreshCallError::retryable)?;
                validate_refresh_location(
                    &refresh_url,
                    &status_url,
                    outcome.headers.location.as_deref(),
                )
                .map_err(RefreshCallError::retryable)?;
                let delay = retry_after_duration(outcome.headers.retry_after)
                    .unwrap_or(REFRESH_POLL_INTERVAL);
                self.wait_for_refresh_started(&accepted.job_id, &status_url, delay)
                    .await
            }
        }
    }

    async fn wait_for_refresh_started(
        &self,
        job_id: &str,
        status_url: &Url,
        initial_delay: Duration,
    ) -> Result<RefreshOutcome, RefreshCallError> {
        let deadline = Instant::now() + REFRESH_MAX_WAIT;
        let mut delay = initial_delay;

        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if delay > remaining {
                return Err(RefreshCallError::retryable(BackendError::new(
                    BackendErrorCategory::Unavailable,
                )));
            }
            if !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }
            let request = wire::GetRefreshJobRequest {
                path: wire::GetRefreshJobRequestPath {
                    job_id: job_id.to_string(),
                },
            };
            let response = self
                .inner
                .get_refresh_job(request)
                .await
                .map_err(|error| RefreshCallError::retryable(map_anyhow_error(&error)))?;
            let page = match classify_api_response(response).await {
                Ok(ApiOutcome::Success(page)) => page,
                Ok(ApiOutcome::NotModified) => {
                    return Err(RefreshCallError::retryable(internal()));
                }
                Err(error) if error.category == BackendErrorCategory::NotFound => {
                    return Err(RefreshCallError::terminal(error));
                }
                Err(error) => return Err(RefreshCallError::retryable(error)),
            };
            match page.body.status {
                wire::RefreshJobStatus::Completed => {
                    let mut failures = page.body.failures.unwrap_or_default();
                    if let Some(link) = page.body.links.and_then(|links| links.next) {
                        failures.extend(
                            self.collect_refresh_failures(job_id, status_url, link)
                                .await
                                .map_err(RefreshCallError::retryable)?,
                        );
                    }
                    return Ok(refresh_outcome_from_failures(failures));
                }
                wire::RefreshJobStatus::Failed => {
                    return Err(RefreshCallError::terminal(BackendError::new(
                        BackendErrorCategory::Unavailable,
                    )));
                }
                wire::RefreshJobStatus::Running => {
                    delay = retry_after_duration(page.headers.retry_after)
                        .unwrap_or(REFRESH_POLL_INTERVAL);
                }
            }
        }
    }

    async fn collect_refresh_failures(
        &self,
        job_id: &str,
        status_url: &Url,
        first_link: String,
    ) -> Result<Vec<wire::RefreshFailure>, BackendError> {
        let endpoint = self.endpoint(&["refresh", job_id, "failures"])?;
        let mut failures = Vec::new();
        let mut next = Some((status_url.clone(), first_link));
        let mut seen_links = HashSet::new();

        while let Some((requested_url, link)) = next.take() {
            let next_url = resolve_link(&requested_url, &endpoint, &link)?;
            if !seen_links.insert(next_url.clone()) {
                return Err(internal());
            }
            let cursor = extract_cursor(&next_url)?;
            let request = wire::ListRefreshFailuresRequest {
                path: wire::ListRefreshFailuresRequestPath {
                    job_id: job_id.to_string(),
                },
                query: wire::ListRefreshFailuresRequestQuery {
                    limit: None,
                    cursor: Some(cursor),
                },
            };
            let response = self
                .inner
                .list_refresh_failures(request)
                .await
                .map_err(|error| map_anyhow_error(&error))?;
            let page = match classify_api_response(response).await? {
                ApiOutcome::Success(page) => page,
                ApiOutcome::NotModified => return Err(internal()),
            };
            failures.extend(page.items);
            next = page
                .links
                .and_then(|links| links.next)
                .map(|link| (endpoint.clone(), link));
        }
        Ok(failures)
    }
}

pub(crate) fn v1_base_url(base_url: &str) -> Result<Url, BackendError> {
    Url::parse(&format!(
        "{}/{SERVICE_ROOT}",
        base_url.trim_end_matches('/')
    ))
    .map_err(|_| BackendError::new(BackendErrorCategory::Unreachable))
}

fn resolve_next_link(endpoint: &Url, link: &str) -> Result<Url, BackendError> {
    resolve_link(endpoint, endpoint, link)
}

fn resolve_link(requested_url: &Url, expected_url: &Url, link: &str) -> Result<Url, BackendError> {
    let candidate = requested_url.join(link).map_err(|_| internal())?;
    if candidate.origin() != expected_url.origin()
        || candidate.path() != expected_url.path()
        || candidate.fragment().is_some()
    {
        return Err(internal());
    }
    Ok(candidate)
}

fn extract_cursor(url: &Url) -> Result<String, BackendError> {
    let mut cursors = url.query_pairs().filter(|(key, _)| key == "cursor");
    let Some((_, value)) = cursors.next() else {
        return Err(internal());
    };
    if value.is_empty() || cursors.next().is_some() {
        return Err(internal());
    }
    Ok(value.into_owned())
}

async fn classify_api_response<Value, Failure>(
    response: wire::ApiResponse<Value, Failure>,
) -> Result<ApiOutcome<Value>, BackendError>
where
    Failure: ApiFailure,
{
    match response {
        wire::ApiResponse::Ok(value)
        | wire::ApiResponse::Created(value)
        | wire::ApiResponse::Accepted(value) => Ok(ApiOutcome::Success(value)),
        wire::ApiResponse::NoContent => Err(internal()),
        wire::ApiResponse::NotModified(_) => Ok(ApiOutcome::NotModified),
        wire::ApiResponse::BadRequest(failure) => {
            Err(failure.into_backend_error(StatusCode::BAD_REQUEST))
        }
        wire::ApiResponse::Unauthorized(failure) => {
            Err(failure.into_backend_error(StatusCode::UNAUTHORIZED))
        }
        wire::ApiResponse::Forbidden(failure) => {
            Err(failure.into_backend_error(StatusCode::FORBIDDEN))
        }
        wire::ApiResponse::NotFound(failure) => {
            Err(failure.into_backend_error(StatusCode::NOT_FOUND))
        }
        wire::ApiResponse::Conflict(failure) => {
            Err(failure.into_backend_error(StatusCode::CONFLICT))
        }
        wire::ApiResponse::TooManyRequests(failure) => {
            Err(failure.into_backend_error(StatusCode::TOO_MANY_REQUESTS))
        }
        wire::ApiResponse::ServiceUnavailable(failure) => {
            Err(failure.into_backend_error(StatusCode::SERVICE_UNAVAILABLE))
        }
        wire::ApiResponse::Success(status) => Err(BackendError::new(category_from_status(status))),
        wire::ApiResponse::Other(response) => Err(map_other_response(*response).await),
    }
}

async fn map_other_response(response: reqwest::Response) -> BackendError {
    let status = response.status();
    let retry_after = parse_retry_after_header(response.headers().get(RETRY_AFTER));
    let content_type = response
        .headers()
        .get(http::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    if (content_type.ends_with("/json") || content_type.ends_with("+json"))
        && let Ok(problem) =
            <reqwest::Response as oas3_gen_support::Diagnostics<wire::Problem>>::json_with_diagnostics(
                response,
            )
            .await
    {
        return problem_backend_error(status, retry_after, Some(&problem));
    }
    problem_backend_error(status, retry_after, None)
}

pub(crate) fn problem_backend_error(
    status: StatusCode,
    retry_after_header: Option<i64>,
    problem: Option<&wire::Problem>,
) -> BackendError {
    let category = problem
        .and_then(|problem| category_from_code(&problem.code))
        .unwrap_or_else(|| category_from_status(status));
    let retry_after = problem
        .and_then(|problem| problem.retry_after)
        .or(retry_after_header)
        .and_then(|seconds| u64::try_from(seconds).ok());
    match retry_after {
        Some(seconds) => BackendError::new(category).with_retry_after(seconds),
        None => BackendError::new(category),
    }
}

fn category_from_code(code: &wire::ErrorCode) -> Option<BackendErrorCategory> {
    Some(match code {
        wire::ErrorCode::Unreachable => BackendErrorCategory::Unreachable,
        wire::ErrorCode::NetworkFailure => BackendErrorCategory::NetworkFailure,
        wire::ErrorCode::Unavailable => BackendErrorCategory::Unavailable,
        wire::ErrorCode::RateLimited => BackendErrorCategory::RateLimited,
        wire::ErrorCode::SessionExpired => BackendErrorCategory::SessionExpired,
        wire::ErrorCode::Unauthorized => BackendErrorCategory::Unauthorized,
        wire::ErrorCode::Unsupported => BackendErrorCategory::Unsupported,
        wire::ErrorCode::NotFound => BackendErrorCategory::NotFound,
        wire::ErrorCode::ValidationFailed => BackendErrorCategory::Validation,
        wire::ErrorCode::StorageUnavailable => BackendErrorCategory::StorageUnavailable,
        wire::ErrorCode::Cancelled => BackendErrorCategory::Cancelled,
        wire::ErrorCode::Conflict | wire::ErrorCode::SyncTokenExpired => {
            BackendErrorCategory::Conflict
        }
        wire::ErrorCode::Internal => BackendErrorCategory::Internal,
        wire::ErrorCode::Other(_) => return None,
    })
}

fn category_from_status(status: StatusCode) -> BackendErrorCategory {
    match status {
        StatusCode::UNAUTHORIZED => BackendErrorCategory::SessionExpired,
        StatusCode::FORBIDDEN => BackendErrorCategory::Unauthorized,
        StatusCode::NOT_FOUND => BackendErrorCategory::NotFound,
        StatusCode::TOO_MANY_REQUESTS => BackendErrorCategory::RateLimited,
        StatusCode::BAD_REQUEST | StatusCode::UNPROCESSABLE_ENTITY => {
            BackendErrorCategory::Validation
        }
        StatusCode::CONFLICT => BackendErrorCategory::Conflict,
        StatusCode::SERVICE_UNAVAILABLE => BackendErrorCategory::Unavailable,
        StatusCode::METHOD_NOT_ALLOWED | StatusCode::NOT_IMPLEMENTED => {
            BackendErrorCategory::Unsupported
        }
        _ => BackendErrorCategory::Internal,
    }
}

fn parse_retry_after_header(value: Option<&http::HeaderValue>) -> Option<i64> {
    value
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<i64>().ok())
        .filter(|seconds| *seconds >= 0)
}

pub(crate) fn retry_after_duration(seconds: Option<i64>) -> Option<Duration> {
    seconds
        .and_then(|seconds| u64::try_from(seconds).ok())
        .map(Duration::from_secs)
}

fn refresh_outcome(outcome: wire::RefreshOutcome) -> RefreshOutcome {
    refresh_outcome_from_failures(outcome.failures)
}

fn refresh_outcome_from_failures(failures: Vec<wire::RefreshFailure>) -> RefreshOutcome {
    RefreshOutcome {
        failures: failures.into_iter().map(map_refresh_failure).collect(),
    }
}

fn map_refresh_failure(failure: wire::RefreshFailure) -> RefreshFailure {
    RefreshFailure {
        source_id: failure.source_id,
        category: category_from_code(&failure.code).unwrap_or(BackendErrorCategory::Internal),
    }
}

pub(crate) fn validate_refresh_location(
    refresh_url: &Url,
    expected_status_url: &Url,
    location: Option<&str>,
) -> Result<(), BackendError> {
    let Some(location) = location.filter(|value| !value.is_empty()) else {
        return Ok(());
    };
    let candidate = refresh_url.join(location).map_err(|_| internal())?;
    if candidate.origin() != expected_status_url.origin()
        || candidate.path() != expected_status_url.path()
        || candidate.query().is_some()
        || candidate.fragment().is_some()
    {
        return Err(internal());
    }
    Ok(())
}

fn map_source(source: wire::Source) -> Source {
    Source {
        source_id: source.source_id,
        title: source.title,
        site_url: source.site_url,
        feed_url: source.feed_url,
        icon_url: source.icon_url,
    }
}

fn map_article_summary(item: wire::ArticleSummary) -> Result<ArticleSummary, BackendError> {
    let source_id = item.source_id.ok_or_else(internal)?;
    let title = item.title.ok_or_else(internal)?;
    let published_at = item.published_at.ok_or_else(internal)?.to_string();
    let state = item.state.ok_or_else(internal)?;
    Ok(ArticleSummary {
        article_id: item.article_id,
        source_id,
        title,
        published_at,
        excerpt: item.excerpt,
        original_url: item.original_url,
        state: map_article_state(&state),
    })
}

fn map_article_state(state: &wire::ArticleState) -> ArticleState {
    ArticleState {
        reading_state: match state.reading_state {
            wire::ReadingState::Unread => ReadingState::Unread,
            wire::ReadingState::InProgress => ReadingState::InProgress,
            wire::ReadingState::Read => ReadingState::Read,
        },
        read_later: state.read_later,
        starred: state.starred,
        dismissed: state.dismissed,
    }
}

fn accumulate_changes(
    accumulator: &mut DeltaAccumulator,
    changes: wire::ChangeSet,
) -> Result<(), BackendError> {
    if let Some(subscriptions) = changes.subscriptions {
        accumulator
            .subscriptions_added
            .extend(subscriptions.added.into_iter().map(map_source));
        accumulator
            .subscriptions_updated
            .extend(subscriptions.updated.into_iter().map(map_source));
        accumulator
            .subscriptions_removed
            .extend(
                subscriptions
                    .removed
                    .into_iter()
                    .map(|removed| SourceRemoval {
                        source_id: removed.source_id,
                    }),
            );
    }
    if let Some(content) = changes.content {
        for item in content.added {
            accumulator.content_added.push(map_article_summary(item)?);
        }
        for item in content.updated {
            accumulator.content_updated.push(map_article_summary(item)?);
        }
    }
    if let Some(state) = changes.state {
        accumulator
            .state_changed
            .extend(state.into_iter().map(|change| ArticleStateChange {
                article_id: change.article_id,
                state: map_article_state(&change.state),
            }));
    }
    Ok(())
}

fn map_anyhow_error(error: &anyhow::Error) -> BackendError {
    if let Some(reqwest_error) = error.downcast_ref::<reqwest::Error>() {
        return map_request_error(reqwest_error);
    }
    if let Some(diagnostics) = error.downcast_ref::<oas3_gen_support::DiagnosticsError>() {
        if let oas3_gen_support::DiagnosticsError::BodyReadError(reqwest_error) = diagnostics {
            return map_request_error(reqwest_error);
        }
        return internal();
    }
    if error
        .downcast_ref::<validator::ValidationErrors>()
        .is_some()
        || error
            .downcast_ref::<http::header::InvalidHeaderValue>()
            .is_some()
    {
        return BackendError::new(BackendErrorCategory::Validation);
    }
    internal()
}

fn map_request_error(error: &reqwest::Error) -> BackendError {
    let category = if error.is_connect() || error.is_timeout() {
        if error.is_timeout() && !error.is_connect() {
            BackendErrorCategory::NetworkFailure
        } else {
            BackendErrorCategory::Unreachable
        }
    } else {
        BackendErrorCategory::NetworkFailure
    };
    BackendError::new(category)
}

fn internal() -> BackendError {
    BackendError::new(BackendErrorCategory::Internal)
}

fn invalid_problem() -> wire::Problem {
    wire::Problem {
        r#type: String::new(),
        title: String::new(),
        status: 0,
        detail: None,
        code: wire::ErrorCode::Other(String::new()),
        retry_after: None,
        fields: None,
        additional_properties: IndexMap::new(),
    }
}

pub(crate) async fn parse_problem_response(
    response: reqwest::Response,
) -> Result<wire::Problem, oas3_gen_support::DiagnosticsError> {
    match <reqwest::Response as oas3_gen_support::Diagnostics<wire::Problem>>::json_with_diagnostics(
        response,
    )
    .await
    {
        Ok(problem) => Ok(problem),
        Err(oas3_gen_support::DiagnosticsError::DeserializationError { .. }) => Ok(invalid_problem()),
        Err(error) => Err(error),
    }
}
