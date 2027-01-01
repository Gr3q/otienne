use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use otium_freshrss_auth::{FreshRssConnectionAccess, FreshRssSessionAccess};
use otium_reader_core::{
    AppStorage, ArticlePage, ArticleSummary, BackendError, BackendErrorCategory, BackendScope,
    FeedBackend, FeedQuery, FeedSnapshot, RefreshFailure, RefreshOutcome, Source, list_feed_page,
};
use reqwest::header::{HeaderMap, LOCATION, RETRY_AFTER};
use reqwest::{Client, Method, StatusCode, Url};
use serde::Deserialize;
use serde_json::json;

const BACKEND_KIND: &str = "freshrss";
const SERVICE_ROOT: &str = "api/misc.php/Otium/v1";
const REFRESH_PAGE: u32 = 200;
const REFRESH_POLL_INTERVAL: Duration = Duration::from_millis(250);
const REFRESH_MAX_WAIT: Duration = Duration::from_secs(120);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Deserialize)]
struct SubscriptionsResponse {
    #[serde(default)]
    items: Vec<Source>,
    #[serde(default)]
    links: PageLinks,
}

#[derive(Deserialize)]
struct ArticlesResponse {
    #[serde(default)]
    items: Vec<ArticleSummary>,
    #[serde(default)]
    links: PageLinks,
}

#[derive(Deserialize, Default)]
struct PageLinks {
    #[serde(default)]
    next: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RefreshFailureResponse {
    #[serde(default)]
    source_id: Option<String>,
    code: String,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct RefreshOutcomeResponse {
    #[serde(default)]
    failures: Vec<RefreshFailureResponse>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RefreshJob {
    status: String,
    #[serde(default)]
    failures: Vec<RefreshFailureResponse>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RefreshAccepted {
    job_id: String,
}

#[derive(Deserialize)]
struct Problem {
    code: Option<String>,
}

struct RawResponse {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

enum RefreshStart {
    Completed(RefreshOutcome),
    Accepted {
        status_url: Url,
        retry_after: Duration,
    },
}

pub struct FreshRssBackendAdapter {
    client: Client,
    sessions: FreshRssSessionAccess,
    storage: Arc<dyn AppStorage>,
}

impl FreshRssBackendAdapter {
    /// Creates the `FreshRSS` extension read adapter.
    ///
    /// # Errors
    ///
    /// Returns `internal` when the HTTP client cannot be initialized.
    pub fn new(
        sessions: FreshRssSessionAccess,
        storage: Arc<dyn AppStorage>,
    ) -> Result<Self, BackendError> {
        let client = Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .user_agent(format!("Otium/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
        Ok(Self {
            client,
            sessions,
            storage,
        })
    }

    fn load_stored_snapshot(
        &self,
        scope: &BackendScope,
    ) -> Result<Option<FeedSnapshot>, BackendError> {
        self.storage
            .load_feed_snapshot(&scope.account)
            .map_err(|_| BackendError::new(BackendErrorCategory::StorageUnavailable))
    }

    fn load_snapshot(&self, scope: &BackendScope) -> Result<FeedSnapshot, BackendError> {
        Ok(self.load_stored_snapshot(scope)?.unwrap_or_default())
    }

    fn save_snapshot(
        &self,
        scope: &BackendScope,
        snapshot: &FeedSnapshot,
    ) -> Result<(), BackendError> {
        self.storage
            .save_feed_snapshot(&scope.account, snapshot)
            .map_err(|_| BackendError::new(BackendErrorCategory::StorageUnavailable))
    }

    fn connection(&self, scope: &BackendScope) -> Result<FreshRssConnectionAccess, BackendError> {
        self.sessions
            .connection(&scope.session.session_ref)
            .ok_or_else(|| BackendError::new(BackendErrorCategory::SessionExpired))
    }

    async fn fetch_snapshot(&self, scope: &BackendScope) -> Result<FeedSnapshot, BackendError> {
        let connection = self.connection(scope)?;
        let sources =
            fetch_subscriptions(&self.client, &connection.base_url, &connection.token).await?;
        let mut articles = Vec::new();
        let mut seen_links = Vec::new();
        let mut next = Some(service_url(
            &connection.base_url,
            &format!("articles?view=feed&showRead=true&limit={REFRESH_PAGE}"),
        )?);
        while let Some(url) = next.take() {
            if seen_links.contains(&url) {
                break;
            }
            seen_links.push(url.clone());
            let page: ArticlesResponse = self
                .send_json(Method::GET, url.clone(), &connection.token, None)
                .await?;
            articles.extend(page.items);
            next = page
                .links
                .next
                .map(|link| url.join(&link))
                .transpose()
                .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
        }
        articles.sort_by(|left, right| {
            right
                .published_at
                .cmp(&left.published_at)
                .then_with(|| right.article_id.cmp(&left.article_id))
        });
        Ok(FeedSnapshot { sources, articles })
    }

    async fn send_raw(
        &self,
        method: Method,
        url: Url,
        token: &str,
        body: Option<serde_json::Value>,
    ) -> Result<RawResponse, BackendError> {
        send_request_raw(&self.client, method, url, token, body).await
    }

    async fn send_json<T: for<'de> Deserialize<'de>>(
        &self,
        method: Method,
        url: Url,
        token: &str,
        body: Option<serde_json::Value>,
    ) -> Result<T, BackendError> {
        let response = self.send_raw(method, url, token, body).await?;
        serde_json::from_slice(&response.body)
            .map_err(|_| BackendError::new(BackendErrorCategory::Internal))
    }
}

#[async_trait]
impl FeedBackend for FreshRssBackendAdapter {
    fn backend_kind(&self) -> &'static str {
        BACKEND_KIND
    }

    async fn list_sources(&self, scope: &BackendScope) -> Result<Vec<Source>, BackendError> {
        Ok(self.load_snapshot(scope)?.sources)
    }

    async fn list_feed(
        &self,
        scope: &BackendScope,
        query: &FeedQuery,
    ) -> Result<ArticlePage, BackendError> {
        list_feed_page(&self.load_snapshot(scope)?, query)
    }

    async fn ensure_initial_snapshot(
        &self,
        scope: &BackendScope,
    ) -> Result<RefreshOutcome, BackendError> {
        if self.load_stored_snapshot(scope)?.is_some() {
            return Ok(RefreshOutcome::default());
        }
        self.refresh(scope).await
    }

    async fn refresh(&self, scope: &BackendScope) -> Result<RefreshOutcome, BackendError> {
        let connection = self.connection(scope)?;
        let refresh_url = service_url(&connection.base_url, "refresh")?;
        let response = self
            .send_raw(
                Method::POST,
                refresh_url.clone(),
                &connection.token,
                Some(json!({})),
            )
            .await?;
        let outcome = match parse_refresh_start(
            response.status,
            &response.headers,
            &response.body,
            &refresh_url,
        )? {
            RefreshStart::Completed(outcome) => outcome,
            RefreshStart::Accepted {
                status_url,
                retry_after,
            } => {
                wait_for_refresh_started(&self.client, &connection.token, status_url, retry_after)
                    .await?
            }
        };
        let snapshot = self.fetch_snapshot(scope).await?;
        self.save_snapshot(scope, &snapshot)?;
        Ok(outcome)
    }
}

async fn fetch_subscriptions(
    client: &Client,
    base_url: &str,
    token: &str,
) -> Result<Vec<Source>, BackendError> {
    let mut sources = Vec::new();
    let mut seen_links = Vec::new();
    let mut next = Some(service_url(
        base_url,
        &format!("subscriptions?limit={REFRESH_PAGE}"),
    )?);
    while let Some(url) = next.take() {
        if seen_links.contains(&url) {
            break;
        }
        seen_links.push(url.clone());
        let response = send_request_raw(client, Method::GET, url.clone(), token, None).await?;
        let page: SubscriptionsResponse = serde_json::from_slice(&response.body)
            .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
        sources.extend(page.items);
        next = page
            .links
            .next
            .map(|link| url.join(&link))
            .transpose()
            .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
    }
    Ok(sources)
}

async fn send_request_raw(
    client: &Client,
    method: Method,
    url: Url,
    token: &str,
    body: Option<serde_json::Value>,
) -> Result<RawResponse, BackendError> {
    let mut request = client
        .request(method, url)
        .bearer_auth(token)
        .header("Cache-Control", "no-store");
    if let Some(body) = body {
        request = request.json(&body);
    }
    let response = request
        .send()
        .await
        .map_err(|error| map_request_error(&error))?;
    let status = response.status();
    let headers = response.headers().clone();
    let body = response
        .bytes()
        .await
        .map_err(|_| BackendError::new(BackendErrorCategory::NetworkFailure))?
        .to_vec();
    if !status.is_success() {
        return Err(problem_error(status, &body));
    }
    Ok(RawResponse {
        status,
        headers,
        body,
    })
}

fn parse_refresh_start(
    status: StatusCode,
    headers: &HeaderMap,
    body: &[u8],
    refresh_url: &Url,
) -> Result<RefreshStart, BackendError> {
    match status {
        StatusCode::OK => {
            let response: RefreshOutcomeResponse = serde_json::from_slice(body)
                .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
            Ok(RefreshStart::Completed(outcome_from_response(response)))
        }
        StatusCode::ACCEPTED => {
            let accepted: RefreshAccepted = serde_json::from_slice(body)
                .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
            let status_url = refresh_status_url(refresh_url, headers, &accepted.job_id)?;
            let retry_after = parse_retry_after(headers).unwrap_or(REFRESH_POLL_INTERVAL);
            Ok(RefreshStart::Accepted {
                status_url,
                retry_after,
            })
        }
        _ => Err(BackendError::new(BackendErrorCategory::Internal)),
    }
}

async fn wait_for_refresh_started(
    client: &Client,
    token: &str,
    status_url: Url,
    initial_retry_after: Duration,
) -> Result<RefreshOutcome, BackendError> {
    let deadline = Instant::now() + REFRESH_MAX_WAIT;
    let mut delay = initial_retry_after;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if delay > remaining {
            return Err(BackendError::new(BackendErrorCategory::Unavailable));
        }
        if !delay.is_zero() {
            tokio::time::sleep(delay).await;
        }
        let response =
            send_request_raw(client, Method::GET, status_url.clone(), token, None).await?;
        let job: RefreshJob = serde_json::from_slice(&response.body)
            .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
        match job.status.as_str() {
            "completed" => {
                return Ok(outcome_from_response(RefreshOutcomeResponse {
                    failures: job.failures,
                }));
            }
            "failed" => return Err(BackendError::new(BackendErrorCategory::Unavailable)),
            "running" => {
                delay = parse_retry_after(&response.headers).unwrap_or(REFRESH_POLL_INTERVAL);
            }
            _ => return Err(BackendError::new(BackendErrorCategory::Internal)),
        }
    }
}

fn outcome_from_response(response: RefreshOutcomeResponse) -> RefreshOutcome {
    let failures = response
        .failures
        .into_iter()
        .map(|failure| RefreshFailure {
            source_id: failure.source_id,
            category: category_from_code(&failure.code).unwrap_or(BackendErrorCategory::Internal),
        })
        .collect();
    RefreshOutcome { failures }
}

fn refresh_status_url(
    refresh_url: &Url,
    headers: &HeaderMap,
    job_id: &str,
) -> Result<Url, BackendError> {
    let location = headers
        .get(LOCATION)
        .and_then(|value| value.to_str().ok())
        .filter(|value| !value.is_empty());
    let candidate = if let Some(location) = location {
        refresh_url
            .join(location)
            .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?
    } else {
        refresh_url
            .join(&format!("refresh/{job_id}"))
            .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?
    };
    if candidate.origin() != refresh_url.origin() {
        return Err(BackendError::new(BackendErrorCategory::Internal));
    }
    Ok(candidate)
}

fn parse_retry_after(headers: &HeaderMap) -> Option<Duration> {
    headers
        .get(RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<u64>().ok())
        .map(Duration::from_secs)
}

fn service_url(base_url: &str, path: &str) -> Result<Url, BackendError> {
    Url::parse(&format!("{base_url}/{SERVICE_ROOT}/{path}"))
        .map_err(|_| BackendError::new(BackendErrorCategory::Unreachable))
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

fn problem_error(status: StatusCode, bytes: &[u8]) -> BackendError {
    let code = serde_json::from_slice::<Problem>(bytes)
        .ok()
        .and_then(|problem| problem.code);
    let category = code
        .as_deref()
        .and_then(category_from_code)
        .unwrap_or(match status {
            StatusCode::UNAUTHORIZED => BackendErrorCategory::SessionExpired,
            StatusCode::FORBIDDEN => BackendErrorCategory::Unauthorized,
            StatusCode::NOT_FOUND => BackendErrorCategory::NotFound,
            StatusCode::TOO_MANY_REQUESTS => BackendErrorCategory::RateLimited,
            StatusCode::BAD_REQUEST | StatusCode::UNPROCESSABLE_ENTITY => {
                BackendErrorCategory::Validation
            }
            StatusCode::CONFLICT => BackendErrorCategory::Conflict,
            StatusCode::SERVICE_UNAVAILABLE => BackendErrorCategory::Unavailable,
            _ => BackendErrorCategory::Internal,
        });
    BackendError::new(category)
}

fn category_from_code(code: &str) -> Option<BackendErrorCategory> {
    Some(match code {
        "unreachable" => BackendErrorCategory::Unreachable,
        "networkFailure" => BackendErrorCategory::NetworkFailure,
        "unavailable" => BackendErrorCategory::Unavailable,
        "rateLimited" => BackendErrorCategory::RateLimited,
        "sessionExpired" => BackendErrorCategory::SessionExpired,
        "unauthorized" => BackendErrorCategory::Unauthorized,
        "unsupported" => BackendErrorCategory::Unsupported,
        "notFound" => BackendErrorCategory::NotFound,
        "validationFailed" => BackendErrorCategory::Validation,
        "storageUnavailable" => BackendErrorCategory::StorageUnavailable,
        "cancelled" => BackendErrorCategory::Cancelled,
        "conflict" | "syncTokenExpired" => BackendErrorCategory::Conflict,
        "internal" => BackendErrorCategory::Internal,
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
