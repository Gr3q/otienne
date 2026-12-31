use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use otium_freshrss_auth::{FreshRssConnectionAccess, FreshRssSessionAccess};
use otium_reader_core::{
    AppStorage, ArticlePage, ArticleSummary, BackendError, BackendErrorCategory, BackendScope,
    FeedBackend, FeedQuery, FeedSnapshot, Source, list_feed_page,
};
use reqwest::{Client, Method, StatusCode, Url};
use serde::Deserialize;
use serde_json::json;

const BACKEND_KIND: &str = "freshrss";
const SERVICE_ROOT: &str = "api/misc.php/Otium/v1";
const REFRESH_PAGE: u32 = 200;
const REFRESH_POLL_INTERVAL: Duration = Duration::from_millis(250);
const REFRESH_MAX_POLLS: usize = 480;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Deserialize)]
struct SubscriptionsResponse {
    #[serde(default)]
    items: Vec<Source>,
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
struct RefreshJob {
    status: String,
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
        let subscriptions_url = service_url(&connection.base_url, "subscriptions")?;
        let subscriptions: SubscriptionsResponse = self
            .send_json(Method::GET, subscriptions_url, &connection.token, None)
            .await?;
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
        Ok(FeedSnapshot {
            sources: subscriptions.items,
            articles,
        })
    }

    async fn send_raw(
        &self,
        method: Method,
        url: Url,
        token: &str,
        body: Option<serde_json::Value>,
    ) -> Result<(StatusCode, Vec<u8>), BackendError> {
        let mut request = self
            .client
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
        let bytes = response
            .bytes()
            .await
            .map_err(|_| BackendError::new(BackendErrorCategory::NetworkFailure))?;
        if !status.is_success() {
            return Err(problem_error(status, &bytes));
        }
        Ok((status, bytes.to_vec()))
    }

    async fn send_json<T: for<'de> Deserialize<'de>>(
        &self,
        method: Method,
        url: Url,
        token: &str,
        body: Option<serde_json::Value>,
    ) -> Result<T, BackendError> {
        let (_, bytes) = self.send_raw(method, url, token, body).await?;
        serde_json::from_slice(&bytes)
            .map_err(|_| BackendError::new(BackendErrorCategory::Internal))
    }

    async fn wait_for_refresh(
        &self,
        connection: &FreshRssConnectionAccess,
        job_id: &str,
    ) -> Result<(), BackendError> {
        let url = service_url(&connection.base_url, &format!("refresh/{job_id}"))?;
        for _ in 0..REFRESH_MAX_POLLS {
            let job: RefreshJob = self
                .send_json(Method::GET, url.clone(), &connection.token, None)
                .await?;
            match job.status.as_str() {
                "completed" => return Ok(()),
                "failed" => return Err(BackendError::new(BackendErrorCategory::Unavailable)),
                "running" => tokio::time::sleep(REFRESH_POLL_INTERVAL).await,
                _ => return Err(BackendError::new(BackendErrorCategory::Internal)),
            }
        }
        Err(BackendError::new(BackendErrorCategory::Unavailable))
    }
}

enum RefreshResponse {
    Completed,
    Accepted { job_id: String },
}

fn parse_refresh_response(
    status: StatusCode,
    bytes: &[u8],
) -> Result<RefreshResponse, BackendError> {
    match status {
        StatusCode::OK => Ok(RefreshResponse::Completed),
        StatusCode::ACCEPTED => serde_json::from_slice::<RefreshAccepted>(bytes)
            .map(|accepted| RefreshResponse::Accepted {
                job_id: accepted.job_id,
            })
            .map_err(|_| BackendError::new(BackendErrorCategory::Internal)),
        _ => Err(BackendError::new(BackendErrorCategory::Internal)),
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

    async fn ensure_initial_snapshot(&self, scope: &BackendScope) -> Result<(), BackendError> {
        if self.load_stored_snapshot(scope)?.is_some() {
            return Ok(());
        }
        self.refresh(scope).await
    }

    async fn refresh(&self, scope: &BackendScope) -> Result<(), BackendError> {
        let connection = self.connection(scope)?;
        let refresh_url = service_url(&connection.base_url, "refresh")?;
        let (status, bytes) = self
            .send_raw(
                Method::POST,
                refresh_url,
                &connection.token,
                Some(json!({})),
            )
            .await?;
        if let RefreshResponse::Accepted { job_id } = parse_refresh_response(status, &bytes)? {
            self.wait_for_refresh(&connection, &job_id).await?;
        }
        let snapshot = self.fetch_snapshot(scope).await?;
        self.save_snapshot(scope, &snapshot)
    }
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
        "conflict" => BackendErrorCategory::Conflict,
        "internal" => BackendErrorCategory::Internal,
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
