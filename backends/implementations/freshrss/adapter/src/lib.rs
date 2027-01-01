use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use otium_freshrss_auth::{FreshRssConnectionAccess, FreshRssSessionAccess};
use otium_reader_core::{
    AppStorage, ArticlePage, ArticleState, ArticleSummary, BackendError, BackendErrorCategory,
    BackendScope, FeedBackend, FeedQuery, FeedSnapshot, RefreshFailure, RefreshOutcome, Source,
    list_feed_page,
};
use reqwest::header::{ETAG, HeaderMap, IF_NONE_MATCH, LOCATION, RETRY_AFTER};
use reqwest::{Client, Method, StatusCode, Url};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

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

#[derive(Deserialize, Default)]
struct RefreshFailurePageResponse {
    #[serde(default)]
    items: Vec<RefreshFailureResponse>,
    #[serde(default)]
    links: PageLinks,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RefreshJob {
    status: String,
    #[serde(default)]
    failures: Vec<RefreshFailureResponse>,
    #[serde(default)]
    links: PageLinks,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RefreshAccepted {
    job_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Problem {
    code: Option<String>,
    retry_after: Option<u64>,
}

#[derive(Deserialize, Default)]
struct CapabilitiesResponse {
    #[serde(default)]
    capabilities: HashMap<String, CapabilityAvailability>,
}

#[derive(Deserialize, Default)]
struct CapabilityAvailability {
    #[serde(default)]
    available: bool,
}

#[derive(Clone, Copy, Default)]
struct RemoteCapabilities {
    delta_sync: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SourceRemoval {
    source_id: String,
}

#[derive(Deserialize, Default)]
struct SubscriptionChangesResponse {
    #[serde(default)]
    added: Vec<Source>,
    #[serde(default)]
    updated: Vec<Source>,
    #[serde(default)]
    removed: Vec<SourceRemoval>,
}

#[derive(Deserialize, Default)]
struct ContentChangesResponse {
    #[serde(default)]
    added: Vec<ArticleSummary>,
    #[serde(default)]
    updated: Vec<ArticleSummary>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ArticleStateChangeResponse {
    article_id: String,
    state: ArticleState,
}

#[derive(Deserialize, Default)]
struct ChangeSetResponse {
    #[serde(default)]
    subscriptions: Option<SubscriptionChangesResponse>,
    #[serde(default)]
    content: Option<ContentChangesResponse>,
    #[serde(default)]
    state: Vec<ArticleStateChangeResponse>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChangePageResponse {
    #[serde(default)]
    changes: ChangeSetResponse,
    #[serde(default)]
    links: PageLinks,
    #[serde(default)]
    next_token: Option<String>,
}

#[derive(Default)]
struct DeltaAccumulator {
    subscriptions_added: Vec<Source>,
    subscriptions_updated: Vec<Source>,
    subscriptions_removed: Vec<SourceRemoval>,
    content_added: Vec<ArticleSummary>,
    content_updated: Vec<ArticleSummary>,
    state_changed: Vec<ArticleStateChangeResponse>,
}

impl DeltaAccumulator {
    fn extend(&mut self, changes: ChangeSetResponse) {
        if let Some(subscriptions) = changes.subscriptions {
            self.subscriptions_added.extend(subscriptions.added);
            self.subscriptions_updated.extend(subscriptions.updated);
            self.subscriptions_removed.extend(subscriptions.removed);
        }
        if let Some(content) = changes.content {
            self.content_added.extend(content.added);
            self.content_updated.extend(content.updated);
        }
        self.state_changed.extend(changes.state);
    }
}

struct DeltaResult {
    accumulator: DeltaAccumulator,
    next_token: String,
}

enum SubscriptionsFetch {
    NotModified,
    Full {
        sources: Vec<Source>,
        etag: Option<String>,
    },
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

    fn prepare_refresh_key(
        &self,
        scope: &BackendScope,
        previous: Option<&FeedSnapshot>,
    ) -> Result<String, BackendError> {
        if let Some(key) =
            previous.and_then(|snapshot| snapshot.pending_refresh_idempotency_key.clone())
        {
            return Ok(key);
        }
        let key = Uuid::new_v4().to_string();
        let mut pending = previous.cloned().unwrap_or_default();
        pending.pending_refresh_idempotency_key = Some(key.clone());
        self.save_snapshot(scope, &pending)?;
        Ok(key)
    }

    async fn fetch_capabilities(
        &self,
        base_url: &str,
        token: &str,
    ) -> Result<RemoteCapabilities, BackendError> {
        let url = service_url(base_url, "capabilities")?;
        match self.send_raw(Method::GET, url, token, None).await {
            Ok(response) => parse_capabilities(&response.body),
            Err(error)
                if matches!(
                    error.category,
                    BackendErrorCategory::NotFound | BackendErrorCategory::Unsupported
                ) =>
            {
                Ok(RemoteCapabilities::default())
            }
            Err(error) => Err(error),
        }
    }

    async fn fetch_snapshot(
        &self,
        base_url: &str,
        token: &str,
        previous: &FeedSnapshot,
        baseline_sync_token: Option<String>,
    ) -> Result<FeedSnapshot, BackendError> {
        let subscription_fetch = fetch_subscriptions(
            &self.client,
            base_url,
            token,
            previous.subscriptions_etag.as_deref(),
        )
        .await?;
        let (sources, subscriptions_etag) = match subscription_fetch {
            SubscriptionsFetch::NotModified => (
                previous.sources.clone(),
                previous.subscriptions_etag.clone(),
            ),
            SubscriptionsFetch::Full { sources, etag } => (sources, etag),
        };
        let mut articles = Vec::new();
        let mut seen_links = Vec::new();
        let mut next = Some(service_url(
            base_url,
            &format!("articles?view=feed&showRead=true&limit={REFRESH_PAGE}"),
        )?);
        while let Some(url) = next.take() {
            if seen_links.contains(&url) {
                break;
            }
            seen_links.push(url.clone());
            let page: ArticlesResponse = self
                .send_json(Method::GET, url.clone(), token, None)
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
            sources,
            articles,
            sync_token: baseline_sync_token,
            subscriptions_etag,
            initialized: true,
            pending_refresh_idempotency_key: None,
        })
    }

    async fn fetch_full_snapshot(
        &self,
        base_url: &str,
        token: &str,
        previous: &FeedSnapshot,
        capabilities: RemoteCapabilities,
    ) -> Result<FeedSnapshot, BackendError> {
        let baseline = if capabilities.delta_sync {
            fetch_baseline_token(&self.client, base_url, token).await?
        } else {
            None
        };
        self.fetch_snapshot(base_url, token, previous, baseline)
            .await
    }

    async fn send_raw_options(
        &self,
        method: Method,
        url: Url,
        token: &str,
        body: Option<serde_json::Value>,
        if_none_match: Option<&str>,
        idempotency_key: Option<&str>,
    ) -> Result<Option<RawResponse>, BackendError> {
        send_request_raw_options(
            &self.client,
            method,
            url,
            token,
            body,
            if_none_match,
            idempotency_key,
        )
        .await
    }

    async fn send_raw(
        &self,
        method: Method,
        url: Url,
        token: &str,
        body: Option<serde_json::Value>,
    ) -> Result<RawResponse, BackendError> {
        self.send_raw_options(method, url, token, body, None, None)
            .await?
            .ok_or_else(|| BackendError::new(BackendErrorCategory::Internal))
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
        if self
            .load_stored_snapshot(scope)?
            .is_some_and(|snapshot| snapshot.initialized)
        {
            return Ok(RefreshOutcome::default());
        }
        self.refresh(scope).await
    }

    async fn refresh(&self, scope: &BackendScope) -> Result<RefreshOutcome, BackendError> {
        let connection = self.connection(scope)?;
        let capabilities = self
            .fetch_capabilities(&connection.base_url, &connection.token)
            .await?;
        let refresh_url = service_url(&connection.base_url, "refresh")?;
        let previous = self.load_stored_snapshot(scope)?;
        let idempotency_key = self.prepare_refresh_key(scope, previous.as_ref())?;
        let response = self
            .send_raw_options(
                Method::POST,
                refresh_url.clone(),
                &connection.token,
                Some(json!({})),
                None,
                Some(&idempotency_key),
            )
            .await?
            .ok_or_else(|| BackendError::new(BackendErrorCategory::Internal))?;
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
        let snapshot = match previous.as_ref() {
            Some(previous_snapshot) if capabilities.delta_sync => {
                if let Some(sync_token) = previous_snapshot.sync_token.as_deref() {
                    match fetch_changes(
                        &self.client,
                        &connection.base_url,
                        &connection.token,
                        sync_token,
                    )
                    .await
                    {
                        Ok(result) => {
                            apply_delta(previous_snapshot, result.accumulator, result.next_token)
                        }
                        Err(error) if error.category == BackendErrorCategory::Conflict => {
                            self.fetch_full_snapshot(
                                &connection.base_url,
                                &connection.token,
                                previous_snapshot,
                                capabilities,
                            )
                            .await?
                        }
                        Err(error) => return Err(error),
                    }
                } else {
                    self.fetch_full_snapshot(
                        &connection.base_url,
                        &connection.token,
                        previous_snapshot,
                        capabilities,
                    )
                    .await?
                }
            }
            Some(previous_snapshot) => {
                self.fetch_full_snapshot(
                    &connection.base_url,
                    &connection.token,
                    previous_snapshot,
                    capabilities,
                )
                .await?
            }
            None => {
                let empty = FeedSnapshot::default();
                self.fetch_full_snapshot(
                    &connection.base_url,
                    &connection.token,
                    &empty,
                    capabilities,
                )
                .await?
            }
        };
        self.save_snapshot(scope, &snapshot)?;
        Ok(outcome)
    }
}

async fn fetch_subscriptions(
    client: &Client,
    base_url: &str,
    token: &str,
    if_none_match: Option<&str>,
) -> Result<SubscriptionsFetch, BackendError> {
    let mut sources = Vec::new();
    let mut seen_links = Vec::new();
    let mut next = Some(service_url(
        base_url,
        &format!("subscriptions?limit={REFRESH_PAGE}"),
    )?);
    let mut first = true;
    let mut page_count = 0_usize;
    let mut had_next = false;
    let mut response_etag = None;
    while let Some(url) = next.take() {
        if seen_links.contains(&url) {
            break;
        }
        seen_links.push(url.clone());
        let conditional = if first { if_none_match } else { None };
        let response = send_request_raw_options(
            client,
            Method::GET,
            url.clone(),
            token,
            None,
            conditional,
            None,
        )
        .await?;
        let Some(response) = response else {
            if first && if_none_match.is_some() {
                return Ok(SubscriptionsFetch::NotModified);
            }
            return Err(BackendError::new(BackendErrorCategory::Internal));
        };
        if first {
            response_etag = response
                .headers
                .get(ETAG)
                .and_then(|value| value.to_str().ok())
                .map(ToString::to_string);
        }
        let page: SubscriptionsResponse = serde_json::from_slice(&response.body)
            .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
        sources.extend(page.items);
        had_next = page.links.next.is_some();
        next = page
            .links
            .next
            .map(|link| url.join(&link))
            .transpose()
            .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
        page_count += 1;
        first = false;
    }
    let etag = if page_count == 1 && !had_next {
        response_etag
    } else {
        None
    };
    Ok(SubscriptionsFetch::Full { sources, etag })
}

async fn fetch_baseline_token(
    client: &Client,
    base_url: &str,
    token: &str,
) -> Result<Option<String>, BackendError> {
    let url = service_url(base_url, "changes")?;
    match send_request_raw_options(client, Method::GET, url, token, None, None, None).await {
        Ok(Some(response)) => {
            let page: ChangePageResponse = serde_json::from_slice(&response.body)
                .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
            Ok(page.next_token)
        }
        Ok(None) => Err(BackendError::new(BackendErrorCategory::Internal)),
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

async fn fetch_changes(
    client: &Client,
    base_url: &str,
    token: &str,
    since: &str,
) -> Result<DeltaResult, BackendError> {
    let mut url = service_url(base_url, "changes")?;
    url.query_pairs_mut()
        .append_pair("since", since)
        .append_pair("types", "subscriptions,content,state")
        .append_pair("limit", &REFRESH_PAGE.to_string());
    let mut seen_links = Vec::new();
    let mut accumulator = DeltaAccumulator::default();
    let next_token = loop {
        if seen_links.contains(&url) {
            return Err(BackendError::new(BackendErrorCategory::Internal));
        }
        seen_links.push(url.clone());
        let response = send_request_raw(client, Method::GET, url.clone(), token, None).await?;
        let page: ChangePageResponse = serde_json::from_slice(&response.body)
            .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
        accumulator.extend(page.changes);
        if let Some(next) = page.links.next {
            url = url
                .join(&next)
                .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
            continue;
        }
        break page.next_token;
    };
    let next_token = next_token.ok_or_else(|| BackendError::new(BackendErrorCategory::Internal))?;
    Ok(DeltaResult {
        accumulator,
        next_token,
    })
}

fn parse_capabilities(body: &[u8]) -> Result<RemoteCapabilities, BackendError> {
    let response: CapabilitiesResponse = serde_json::from_slice(body)
        .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
    Ok(RemoteCapabilities {
        delta_sync: response
            .capabilities
            .get("deltaSync")
            .is_some_and(|capability| capability.available),
    })
}

fn apply_delta(
    previous: &FeedSnapshot,
    delta: DeltaAccumulator,
    next_token: String,
) -> FeedSnapshot {
    let subscriptions_changed = !delta.subscriptions_added.is_empty()
        || !delta.subscriptions_updated.is_empty()
        || !delta.subscriptions_removed.is_empty();
    let mut sources: HashMap<String, Source> = previous
        .sources
        .iter()
        .cloned()
        .map(|source| (source.source_id.clone(), source))
        .collect();
    let mut articles: HashMap<String, ArticleSummary> = previous
        .articles
        .iter()
        .cloned()
        .map(|article| (article.article_id.clone(), article))
        .collect();
    let removed_sources: HashSet<String> = delta
        .subscriptions_removed
        .into_iter()
        .map(|removed| removed.source_id)
        .collect();
    for source_id in &removed_sources {
        sources.remove(source_id);
    }
    articles.retain(|_, article| !removed_sources.contains(&article.source_id));
    for source in delta
        .subscriptions_updated
        .into_iter()
        .chain(delta.subscriptions_added)
    {
        sources.insert(source.source_id.clone(), source);
    }
    for mut item in delta.content_added {
        if let Some(existing) = articles.get(&item.article_id) {
            item.state = existing.state.clone();
        }
        articles.insert(item.article_id.clone(), item);
    }
    for mut item in delta.content_updated {
        if let Some(existing) = articles.get(&item.article_id) {
            item.state = existing.state.clone();
        }
        articles.insert(item.article_id.clone(), item);
    }
    for change in delta.state_changed {
        if let Some(article) = articles.get_mut(&change.article_id) {
            article.state = change.state;
        }
    }
    articles.retain(|_, article| sources.contains_key(&article.source_id));
    let mut source_list: Vec<Source> = sources.into_values().collect();
    source_list.sort_by(|left, right| {
        left.title
            .cmp(&right.title)
            .then_with(|| left.source_id.cmp(&right.source_id))
    });
    let mut article_list: Vec<ArticleSummary> = articles.into_values().collect();
    article_list.sort_by(|left, right| {
        right
            .published_at
            .cmp(&left.published_at)
            .then_with(|| right.article_id.cmp(&left.article_id))
    });
    FeedSnapshot {
        sources: source_list,
        articles: article_list,
        sync_token: Some(next_token),
        subscriptions_etag: if subscriptions_changed {
            None
        } else {
            previous.subscriptions_etag.clone()
        },
        initialized: true,
        pending_refresh_idempotency_key: None,
    }
}

async fn send_request_raw_options(
    client: &Client,
    method: Method,
    url: Url,
    token: &str,
    body: Option<serde_json::Value>,
    if_none_match: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<Option<RawResponse>, BackendError> {
    let mut request = client
        .request(method, url)
        .bearer_auth(token)
        .header("Cache-Control", "no-store");
    if let Some(value) = if_none_match {
        request = request.header(IF_NONE_MATCH, value);
    }
    if let Some(value) = idempotency_key {
        request = request.header("Idempotency-Key", value);
    }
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
    if status == StatusCode::NOT_MODIFIED {
        return Ok(None);
    }
    if !status.is_success() {
        return Err(problem_error(status, &headers, &body));
    }
    Ok(Some(RawResponse {
        status,
        headers,
        body,
    }))
}

async fn send_request_raw(
    client: &Client,
    method: Method,
    url: Url,
    token: &str,
    body: Option<serde_json::Value>,
) -> Result<RawResponse, BackendError> {
    send_request_raw_options(client, method, url, token, body, None, None)
        .await?
        .ok_or_else(|| BackendError::new(BackendErrorCategory::Internal))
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
        let RefreshJob {
            status,
            failures,
            links,
        } = serde_json::from_slice(&response.body)
            .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
        match status.as_str() {
            "completed" => {
                let failures = collect_refresh_failures(
                    client,
                    token,
                    status_url.clone(),
                    failures,
                    links.next,
                )
                .await?;
                return Ok(outcome_from_failures(failures));
            }
            "failed" => return Err(BackendError::new(BackendErrorCategory::Unavailable)),
            "running" => {
                delay = parse_retry_after(&response.headers).unwrap_or(REFRESH_POLL_INTERVAL);
            }
            _ => return Err(BackendError::new(BackendErrorCategory::Internal)),
        }
    }
}

async fn collect_refresh_failures(
    client: &Client,
    token: &str,
    job_url: Url,
    mut failures: Vec<RefreshFailureResponse>,
    first_link: Option<String>,
) -> Result<Vec<RefreshFailureResponse>, BackendError> {
    let mut seen_links = Vec::new();
    let mut next = first_link
        .map(|link| job_url.join(&link))
        .transpose()
        .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
    while let Some(url) = next.take() {
        if seen_links.contains(&url) {
            return Err(BackendError::new(BackendErrorCategory::Internal));
        }
        seen_links.push(url.clone());
        let response = send_request_raw(client, Method::GET, url.clone(), token, None).await?;
        let page: RefreshFailurePageResponse = serde_json::from_slice(&response.body)
            .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
        failures.extend(page.items);
        next = page
            .links
            .next
            .map(|link| url.join(&link))
            .transpose()
            .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
    }
    Ok(failures)
}

fn outcome_from_response(response: RefreshOutcomeResponse) -> RefreshOutcome {
    outcome_from_failures(response.failures)
}

fn outcome_from_failures(failures: Vec<RefreshFailureResponse>) -> RefreshOutcome {
    let failures = failures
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

fn problem_error(status: StatusCode, headers: &HeaderMap, bytes: &[u8]) -> BackendError {
    let problem = serde_json::from_slice::<Problem>(bytes).ok();
    let category = problem
        .as_ref()
        .and_then(|problem| problem.code.as_deref())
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
    let error = BackendError::new(category);
    let retry_after = problem
        .and_then(|problem| problem.retry_after)
        .or_else(|| parse_retry_after(headers).map(|delay| delay.as_secs()));
    match retry_after {
        Some(seconds) => error.with_retry_after(seconds),
        None => error,
    }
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
