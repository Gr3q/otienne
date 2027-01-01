use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};

use crate::{AccountRef, Session};

const DEFAULT_PAGE_LIMIT: u32 = 50;
const MAX_PAGE_LIMIT: u32 = 200;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub source_id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feed_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ReadingState {
    Unread,
    InProgress,
    Read,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArticleState {
    pub reading_state: ReadingState,
    #[serde(default)]
    pub read_later: bool,
    #[serde(default)]
    pub starred: bool,
    #[serde(default)]
    pub dismissed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArticleSummary {
    pub article_id: String,
    pub source_id: String,
    pub title: String,
    pub published_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub excerpt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_url: Option<String>,
    pub state: ArticleState,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedSnapshot {
    #[serde(default)]
    pub sources: Vec<Source>,
    #[serde(default)]
    pub articles: Vec<ArticleSummary>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sync_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscriptions_etag: Option<String>,
    #[serde(default)]
    pub initialized: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_refresh_idempotency_key: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceFetchState {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshFailure {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,
    pub category: BackendErrorCategory,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshOutcome {
    #[serde(default)]
    pub failures: Vec<RefreshFailure>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArticlePage {
    pub items: Vec<ArticleSummary>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FeedView {
    #[default]
    Feed,
    LaterReadLater,
    LaterInProgress,
    Favourites,
    Dismissed,
    Source,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FeedQuery {
    pub view: FeedView,
    pub source_id: Option<String>,
    pub show_read: bool,
    pub cursor: Option<String>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendScope {
    pub account: AccountRef,
    pub session: Session,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BackendErrorCategory {
    Unreachable,
    NetworkFailure,
    Unavailable,
    RateLimited,
    SessionExpired,
    Unauthorized,
    Unsupported,
    NotFound,
    Validation,
    StorageUnavailable,
    Cancelled,
    Conflict,
    Internal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackendError {
    pub category: BackendErrorCategory,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_after_seconds: Option<u64>,
}

impl BackendError {
    #[must_use]
    pub const fn new(category: BackendErrorCategory) -> Self {
        Self {
            category,
            retry_after_seconds: None,
        }
    }

    #[must_use]
    pub const fn with_retry_after(mut self, seconds: u64) -> Self {
        self.retry_after_seconds = Some(seconds);
        self
    }
}

impl fmt::Display for BackendError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:?}", self.category)
    }
}

impl std::error::Error for BackendError {}

#[async_trait]
pub trait FeedBackend: Send + Sync {
    fn backend_kind(&self) -> &'static str;

    /// Loads the cached or local source list for a signed-in account.
    ///
    /// # Errors
    ///
    /// Returns a structured backend error when the snapshot cannot be loaded or seeded.
    async fn list_sources(&self, scope: &BackendScope) -> Result<Vec<Source>, BackendError>;

    /// Loads one Feed page without fetching remote content.
    ///
    /// # Errors
    ///
    /// Returns a structured backend error when the snapshot cannot be loaded or the query is invalid.
    async fn list_feed(
        &self,
        scope: &BackendScope,
        query: &FeedQuery,
    ) -> Result<ArticlePage, BackendError>;

    /// Fetches and stores the initial backend snapshot once when no local snapshot exists.
    ///
    /// # Errors
    ///
    /// Returns a structured backend error when the backend fetch or local save fails.
    async fn ensure_initial_snapshot(
        &self,
        scope: &BackendScope,
    ) -> Result<RefreshOutcome, BackendError>;

    /// Fetches current backend content into the local snapshot after an explicit refresh.
    ///
    /// # Errors
    ///
    /// Returns a structured backend error when the backend fetch or local save fails.
    async fn refresh(&self, scope: &BackendScope) -> Result<RefreshOutcome, BackendError>;
}

pub struct BackendCoordinator {
    backends: HashMap<String, Arc<dyn FeedBackend>>,
}

impl BackendCoordinator {
    /// Registers one backend adapter per backend kind.
    ///
    /// # Errors
    ///
    /// Returns `internal` when adapter kinds are duplicated or empty.
    pub fn new(
        backends: impl IntoIterator<Item = Arc<dyn FeedBackend>>,
    ) -> Result<Self, BackendError> {
        let mut map = HashMap::new();
        for backend in backends {
            let kind = backend.backend_kind().to_string();
            if map.insert(kind, backend).is_some() {
                return Err(BackendError::new(BackendErrorCategory::Internal));
            }
        }
        if map.is_empty() {
            return Err(BackendError::new(BackendErrorCategory::Internal));
        }
        Ok(Self { backends: map })
    }

    fn backend(&self, backend_kind: &str) -> Result<Arc<dyn FeedBackend>, BackendError> {
        self.backends
            .get(backend_kind)
            .cloned()
            .ok_or_else(|| BackendError::new(BackendErrorCategory::Unsupported))
    }

    /// Lists sources from the active backend snapshot.
    ///
    /// # Errors
    ///
    /// Returns a structured backend error when the backend is unavailable or storage fails.
    pub async fn list_sources(
        &self,
        backend_kind: &str,
        scope: &BackendScope,
    ) -> Result<Vec<Source>, BackendError> {
        self.backend(backend_kind)?.list_sources(scope).await
    }

    /// Lists one Feed page from the active backend snapshot.
    ///
    /// # Errors
    ///
    /// Returns a structured backend error when the backend is unavailable or storage fails.
    pub async fn list_feed(
        &self,
        backend_kind: &str,
        scope: &BackendScope,
        query: &FeedQuery,
    ) -> Result<ArticlePage, BackendError> {
        self.backend(backend_kind)?.list_feed(scope, query).await
    }

    /// Ensures the active backend has an initial snapshot without refetching existing snapshots.
    ///
    /// # Errors
    ///
    /// Returns a structured backend error when the initial fetch or storage fails.
    pub async fn ensure_initial_snapshot(
        &self,
        backend_kind: &str,
        scope: &BackendScope,
    ) -> Result<RefreshOutcome, BackendError> {
        self.backend(backend_kind)?
            .ensure_initial_snapshot(scope)
            .await
    }

    /// Runs an explicit content refresh for the active backend.
    ///
    /// # Errors
    ///
    /// Returns a structured backend error when the refresh fails.
    pub async fn refresh(
        &self,
        backend_kind: &str,
        scope: &BackendScope,
    ) -> Result<RefreshOutcome, BackendError> {
        self.backend(backend_kind)?.refresh(scope).await
    }
}

/// Filters, sorts, and pages a snapshot using the backend list rules.
///
/// # Errors
///
/// Returns `validation` when the query or cursor is invalid.
pub fn list_feed_page(
    snapshot: &FeedSnapshot,
    query: &FeedQuery,
) -> Result<ArticlePage, BackendError> {
    if query.view == FeedView::Source && query.source_id.is_none() {
        return Err(BackendError::new(BackendErrorCategory::Validation));
    }
    if query.view != FeedView::Source && query.source_id.is_some() {
        return Err(BackendError::new(BackendErrorCategory::Validation));
    }
    let cursor = query
        .cursor
        .as_deref()
        .map(|value| decode_cursor(value, query))
        .transpose()?;
    let limit = query
        .limit
        .unwrap_or(DEFAULT_PAGE_LIMIT)
        .clamp(1, MAX_PAGE_LIMIT);
    let limit =
        usize::try_from(limit).map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
    let mut matching: Vec<&ArticleSummary> = snapshot
        .articles
        .iter()
        .filter(|article| matches_view(article, query))
        .collect();
    matching.sort_by(|left, right| {
        right
            .published_at
            .cmp(&left.published_at)
            .then_with(|| right.article_id.cmp(&left.article_id))
    });
    if let Some(cursor) = cursor {
        matching.retain(|article| {
            article.published_at < cursor.published_at
                || (article.published_at == cursor.published_at
                    && article.article_id < cursor.article_id)
        });
    }
    let has_more = matching.len() > limit;
    let items: Vec<ArticleSummary> = matching.into_iter().take(limit).cloned().collect();
    let next_cursor = if has_more {
        items
            .last()
            .map(|article| encode_cursor(&article.published_at, &article.article_id, query))
    } else {
        None
    };
    Ok(ArticlePage { items, next_cursor })
}

fn matches_view(article: &ArticleSummary, query: &FeedQuery) -> bool {
    let state = &article.state;
    let unread_filter = query.show_read || state.reading_state != ReadingState::Read;
    match query.view {
        FeedView::Feed => !state.dismissed && !state.read_later && unread_filter,
        FeedView::LaterReadLater => !state.dismissed && state.read_later && unread_filter,
        FeedView::LaterInProgress => {
            !state.dismissed && !state.read_later && state.reading_state == ReadingState::InProgress
        }
        FeedView::Favourites => !state.dismissed && state.starred && unread_filter,
        FeedView::Dismissed => state.dismissed && unread_filter,
        FeedView::Source => {
            query.source_id.as_deref() == Some(article.source_id.as_str())
                && !state.dismissed
                && unread_filter
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CursorPayload {
    view: FeedView,
    source_id: Option<String>,
    show_read: bool,
    published_at: String,
    article_id: String,
}

fn encode_cursor(published_at: &str, article_id: &str, query: &FeedQuery) -> String {
    let payload = CursorPayload {
        view: query.view,
        source_id: query.source_id.clone(),
        show_read: query.show_read,
        published_at: published_at.to_string(),
        article_id: article_id.to_string(),
    };
    let json = serde_json::to_string(&payload).unwrap_or_default();
    URL_SAFE_NO_PAD.encode(json)
}

fn decode_cursor(cursor: &str, query: &FeedQuery) -> Result<CursorPayload, BackendError> {
    let decoded = URL_SAFE_NO_PAD
        .decode(cursor)
        .map_err(|_| BackendError::new(BackendErrorCategory::Validation))?;
    let decoded = String::from_utf8(decoded)
        .map_err(|_| BackendError::new(BackendErrorCategory::Validation))?;
    let payload: CursorPayload = serde_json::from_str(&decoded)
        .map_err(|_| BackendError::new(BackendErrorCategory::Validation))?;
    if payload.published_at.is_empty()
        || payload.article_id.is_empty()
        || payload.view != query.view
        || payload.source_id != query.source_id
        || payload.show_read != query.show_read
    {
        return Err(BackendError::new(BackendErrorCategory::Validation));
    }
    Ok(payload)
}

#[cfg(test)]
mod tests;
