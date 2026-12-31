use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use html2text::render::TextDecorator;
use otium_greader_runtime::{DataClient, GReaderRuntime, RuntimeError, models};
use otium_reader_core::{
    AppStorage, ArticlePage, ArticleState, ArticleSummary, BackendError, BackendErrorCategory,
    BackendScope, FeedBackend, FeedQuery, FeedSnapshot, ReadingState, Source, list_feed_page,
};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

const BACKEND_KIND: &str = "greader";
const READING_LIST: &str = "user/-/state/com.google/reading-list";
const READ_STATE: &str = "/state/com.google/read";
const STARRED_STATE: &str = "/state/com.google/starred";
const REFRESH_PAGE: u64 = 200;
const EXCERPT_CHARS: usize = 240;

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

    async fn ensure_initial_snapshot(&self, scope: &BackendScope) -> Result<(), BackendError> {
        if self.load_stored_snapshot(scope)?.is_some() {
            return Ok(());
        }
        let snapshot = self.fetch_snapshot(scope).await?;
        self.save_snapshot(scope, &snapshot)
    }

    async fn refresh(&self, scope: &BackendScope) -> Result<(), BackendError> {
        let snapshot = self.fetch_snapshot(scope).await?;
        self.save_snapshot(scope, &snapshot)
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
    articles.sort_by(|left, right| {
        right
            .published_at
            .cmp(&left.published_at)
            .then_with(|| right.article_id.cmp(&left.article_id))
    });
    Ok(FeedSnapshot { sources, articles })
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

#[derive(Clone, Debug)]
struct ExcerptDecorator;

impl TextDecorator for ExcerptDecorator {
    type Annotation = ();

    fn decorate_link_start(&mut self, _url: &str) -> (String, Self::Annotation) {
        (String::new(), ())
    }

    fn decorate_link_end(&mut self) -> String {
        String::new()
    }

    fn decorate_em_start(&self) -> (String, Self::Annotation) {
        (String::new(), ())
    }

    fn decorate_em_end(&self) -> String {
        String::new()
    }

    fn decorate_strong_start(&self) -> (String, Self::Annotation) {
        (String::new(), ())
    }

    fn decorate_strong_end(&self) -> String {
        String::new()
    }

    fn decorate_strikeout_start(&self) -> (String, Self::Annotation) {
        (String::new(), ())
    }

    fn decorate_strikeout_end(&self) -> String {
        String::new()
    }

    fn decorate_code_start(&self) -> (String, Self::Annotation) {
        (String::new(), ())
    }

    fn decorate_code_end(&self) -> String {
        String::new()
    }

    fn decorate_preformat_first(&self) -> Self::Annotation {}
    fn decorate_preformat_cont(&self) -> Self::Annotation {}

    fn decorate_image(&mut self, _src: &str, _title: &str) -> (String, Self::Annotation) {
        (String::new(), ())
    }

    fn header_prefix(&self, _level: usize) -> String {
        String::new()
    }

    fn quote_prefix(&self) -> String {
        String::new()
    }

    fn unordered_item_prefix(&self) -> String {
        String::new()
    }

    fn ordered_item_prefix(&self, _index: i64) -> String {
        String::new()
    }

    fn make_subblock_decorator(&self) -> Self {
        self.clone()
    }
}

fn plain_excerpt(html: &str) -> String {
    let config = html2text::config::with_decorator(ExcerptDecorator);
    let Ok(text) = config.string_from_read(html.as_bytes(), 100) else {
        return String::new();
    };
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    truncated(&collapsed, EXCERPT_CHARS)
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

fn truncated(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    let mut result: String = value.chars().take(max_chars.saturating_sub(1)).collect();
    result.push('…');
    result
}

fn opaque_id(kind: &str, native: &str) -> String {
    let name = format!("otium:greader:{kind}:{native}");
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
