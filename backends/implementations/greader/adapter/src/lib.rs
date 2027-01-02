use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use async_trait::async_trait;
use calmcolumn_greader_runtime::{DataClient, GReaderRuntime, RuntimeError, models};
use calmcolumn_reader_core::{
    AppStorage, ArticlePage, ArticleState, ArticleSummary, BackendError, BackendErrorCategory,
    BackendScope, FeedBackend, FeedQuery, FeedSnapshot, ReadingState, RefreshOutcome, Source,
    list_feed_page, plain_excerpt,
};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

const BACKEND_KIND: &str = "greader";
const READING_LIST: &str = "user/-/state/com.google/reading-list";
const READ_STATE: &str = "/state/com.google/read";
const STARRED_STATE: &str = "/state/com.google/starred";
const REFRESH_PAGE: u64 = 200;

pub struct GreaderBackendAdapter {
    runtime: GReaderRuntime,
    storage: Arc<dyn AppStorage>,
}

impl GreaderBackendAdapter {
    #[must_use]
    pub fn new(runtime: GReaderRuntime, storage: Arc<dyn AppStorage>) -> Self {
        Self { runtime, storage }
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

    async fn fetch_snapshot(&self, scope: &BackendScope) -> Result<FeedSnapshot, BackendError> {
        let client = self
            .runtime
            .data_client(&scope.session.session_ref.0)
            .map_err(map_runtime_error)?;
        fetch_snapshot(&client).await
    }
}

#[async_trait]
impl FeedBackend for GreaderBackendAdapter {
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
        let snapshot = self.fetch_snapshot(scope).await?;
        self.save_snapshot(scope, &snapshot)?;
        Ok(RefreshOutcome::default())
    }

    async fn refresh(&self, scope: &BackendScope) -> Result<RefreshOutcome, BackendError> {
        let fetched = self.fetch_snapshot(scope).await?;
        let snapshot = match self.load_stored_snapshot(scope)? {
            Some(previous) => merge_snapshots(&previous, fetched),
            None => fetched,
        };
        self.save_snapshot(scope, &snapshot)?;
        Ok(RefreshOutcome::default())
    }
}

async fn fetch_snapshot(client: &DataClient) -> Result<FeedSnapshot, BackendError> {
    let subscriptions = client
        .subscription_list()
        .await
        .map_err(map_runtime_error)?;
    let mut sources = Vec::new();
    let mut source_ids = HashMap::new();
    for feed in subscriptions.subscriptions {
        let source = source_from_feed(&feed);
        source_ids.insert(feed.id, source.source_id.clone());
        sources.push(source);
    }
    let mut articles = Vec::new();
    let mut continuation: Option<String> = None;
    let mut seen_continuations = Vec::new();
    loop {
        let query = models::StreamQuery {
            stream_id: Some(READING_LIST),
            amount: Some(REFRESH_PAGE),
            continuation: continuation.as_deref(),
            ..models::StreamQuery::default()
        };
        let stream = client
            .stream_contents(&query)
            .await
            .map_err(map_runtime_error)?;
        let mut added = 0_usize;
        for item in stream.items {
            let source_id = source_ids
                .get(&item.origin.stream_id)
                .cloned()
                .unwrap_or_else(|| {
                    let source_id = opaque_id("source", &item.origin.stream_id);
                    source_ids.insert(item.origin.stream_id.clone(), source_id.clone());
                    sources.push(Source {
                        source_id: source_id.clone(),
                        title: decode_greader_title(&item.origin.title),
                        site_url: item.origin.html_url.clone(),
                        feed_url: None,
                        icon_url: None,
                    });
                    source_id
                });
            articles.push(article_from_item(&item, &source_id));
            added += 1;
        }
        let next = stream.continuation.filter(|value| !value.is_empty());
        match next {
            Some(next) if !seen_continuations.contains(&next) && added > 0 => {
                seen_continuations.push(next.clone());
                continuation = Some(next);
            }
            _ => break,
        }
    }
    let mut articles = dedupe_articles(articles);
    articles.sort_by(|left, right| {
        right
            .published_at
            .cmp(&left.published_at)
            .then_with(|| right.article_id.cmp(&left.article_id))
    });
    Ok(FeedSnapshot { sources, articles })
}

fn dedupe_articles(articles: Vec<ArticleSummary>) -> Vec<ArticleSummary> {
    let mut seen_article_ids = HashSet::new();
    articles
        .into_iter()
        .filter(|article| seen_article_ids.insert(article.article_id.clone()))
        .collect()
}

fn merge_snapshots(previous: &FeedSnapshot, fetched: FeedSnapshot) -> FeedSnapshot {
    let source_ids: HashSet<String> = fetched
        .sources
        .iter()
        .map(|source| source.source_id.clone())
        .collect();
    let previous_articles: HashMap<String, ArticleSummary> = previous
        .articles
        .iter()
        .cloned()
        .map(|article| (article.article_id.clone(), article))
        .collect();
    let mut articles = HashMap::new();
    for mut article in fetched.articles {
        if let Some(cached) = previous_articles.get(&article.article_id) {
            article.state.read_later = cached.state.read_later;
            article.state.dismissed = cached.state.dismissed;
            if cached.state.reading_state == ReadingState::InProgress
                && article.state.reading_state == ReadingState::Unread
            {
                article.state.reading_state = ReadingState::InProgress;
            }
        }
        articles.insert(article.article_id.clone(), article);
    }
    for cached in previous_articles.into_values() {
        if source_ids.contains(&cached.source_id) {
            articles.entry(cached.article_id.clone()).or_insert(cached);
        }
    }
    let mut article_list: Vec<ArticleSummary> = articles.into_values().collect();
    article_list.sort_by(|left, right| {
        right
            .published_at
            .cmp(&left.published_at)
            .then_with(|| right.article_id.cmp(&left.article_id))
    });
    FeedSnapshot {
        sources: fetched.sources,
        articles: article_list,
    }
}

fn source_from_feed(feed: &models::Feed) -> Source {
    Source {
        source_id: opaque_id("source", &feed.id),
        title: decode_greader_title(&feed.title),
        site_url: feed.html_url.clone(),
        feed_url: Some(feed.url.clone()),
        icon_url: feed.icon_url.clone(),
    }
}

fn article_from_item(item: &models::Item, source_id: &str) -> ArticleSummary {
    let published = item
        .published
        .or_else(|| item.timestamp_usec.map(|value| value / 1_000_000))
        .or(item.updated)
        .unwrap_or(0);
    let published_at = OffsetDateTime::from_unix_timestamp(published)
        .ok()
        .and_then(|value| value.format(&Rfc3339).ok())
        .unwrap_or_else(|| "1970-01-01T00:00:00Z".to_string());
    let title = item
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .map_or_else(|| "Untitled".to_string(), decode_greader_title);
    let excerpt = item
        .content
        .as_ref()
        .map(|content| plain_excerpt(&content.content))
        .filter(|value| !value.is_empty());
    let original_url = item
        .alternate
        .first()
        .map(|alternate| alternate.href.clone());
    let reading_state = if item
        .categories
        .iter()
        .any(|category| category.ends_with(READ_STATE))
    {
        ReadingState::Read
    } else {
        ReadingState::Unread
    };
    let starred = item
        .categories
        .iter()
        .any(|category| category.ends_with(STARRED_STATE));
    ArticleSummary {
        article_id: opaque_id("article", &item.id),
        source_id: source_id.to_string(),
        title,
        published_at,
        excerpt,
        original_url,
        state: ArticleState {
            reading_state,
            read_later: false,
            starred,
            dismissed: false,
        },
    }
}

fn decode_greader_title(title: &str) -> String {
    title
        .chars()
        .map(|character| match character {
            '＆' => '&',
            '＜' => '<',
            '＞' => '>',
            '’' => '\'',
            '＂' => '"',
            '＾' => '^',
            '？' => '?',
            '＼' => '\\',
            '／' => '/',
            '，' => ',',
            '；' => ';',
            other => other,
        })
        .collect::<String>()
        .trim()
        .to_string()
}

fn opaque_id(kind: &str, native: &str) -> String {
    let name = format!("calmcolumn:greader:{kind}:{native}");
    Uuid::new_v5(&Uuid::NAMESPACE_URL, name.as_bytes()).to_string()
}

fn map_runtime_error(error: RuntimeError) -> BackendError {
    let category = match error {
        RuntimeError::Unreachable => BackendErrorCategory::Unreachable,
        RuntimeError::NetworkFailure => BackendErrorCategory::NetworkFailure,
        RuntimeError::InvalidCredentials | RuntimeError::SessionExpired => {
            BackendErrorCategory::SessionExpired
        }
        RuntimeError::AccountUnavailable => BackendErrorCategory::Unavailable,
        RuntimeError::Unauthorized => BackendErrorCategory::Unauthorized,
        RuntimeError::Unsupported => BackendErrorCategory::Unsupported,
        RuntimeError::Internal => BackendErrorCategory::Internal,
    };
    BackendError::new(category)
}

#[cfg(test)]
mod tests;
