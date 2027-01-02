use std::collections::HashMap;
use std::time::Duration;

use calmcolumn_reader_core::{
    ArticleState, ArticleSummary, BackendError, BackendErrorCategory, EXCERPT_CHARS, ReadingState,
    Source, SourceFetchState, html_to_plain_text, plain_text,
};
use feed_rs::model::{Entry, Feed, Link, Text};
use feed_rs::parser;
use futures_util::future::join_all;
use reqwest::header::{ACCEPT, ETAG, HeaderName, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED};
use reqwest::{Client, Response, StatusCode, Url};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_REDIRECTS: usize = 10;
const TITLE_CHARS: usize = 512;
const ACCEPT_VALUE: &str = "application/atom+xml, application/rss+xml, application/feed+json, application/xml;q=0.9, text/xml;q=0.9, */*;q=0.6";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFailure {
    pub source_id: String,
    pub category: BackendErrorCategory,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefreshReport {
    pub sources: Vec<Source>,
    pub articles: Vec<ArticleSummary>,
    pub fetch_states: HashMap<String, SourceFetchState>,
    pub failures: Vec<SourceFailure>,
}

pub struct FeedRefresher {
    client: Client,
}

enum FetchedSource {
    Updated {
        source: Source,
        articles: Vec<ArticleSummary>,
        state: SourceFetchState,
    },
    Unchanged {
        state: SourceFetchState,
    },
}

impl FeedRefresher {
    /// Creates a feed refresher with the shared HTTP client policy.
    ///
    /// # Errors
    ///
    /// Returns `internal` when the HTTP client cannot be initialized.
    pub fn new() -> Result<Self, BackendError> {
        let client = Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .connect_timeout(CONNECT_TIMEOUT)
            .redirect(reqwest::redirect::Policy::limited(MAX_REDIRECTS))
            .user_agent(format!("CalmColumn/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
        Ok(Self { client })
    }

    pub async fn refresh(
        &self,
        sources: &[Source],
        existing_articles: &[ArticleSummary],
        fetch_states: &HashMap<String, SourceFetchState>,
    ) -> RefreshReport {
        let fetched_at = OffsetDateTime::now_utc();
        let fetches = sources.iter().map(|source| {
            let state = fetch_states.get(&source.source_id);
            async move { self.fetch_source(source, state, fetched_at).await }
        });
        let results = join_all(fetches).await;

        let mut existing_by_id: HashMap<String, ArticleSummary> = existing_articles
            .iter()
            .cloned()
            .map(|article| (article.article_id.clone(), article))
            .collect();
        let mut next_sources = Vec::with_capacity(sources.len());
        let mut next_states = HashMap::new();
        let mut failures = Vec::new();

        for (source, result) in sources.iter().zip(results) {
            match result {
                Ok(FetchedSource::Updated {
                    source: updated,
                    articles,
                    state,
                }) => {
                    next_sources.push(updated);
                    next_states.insert(source.source_id.clone(), state);
                    for article in articles {
                        let state = existing_by_id
                            .get(&article.article_id)
                            .map_or_else(unread_state, |existing| existing.state.clone());
                        existing_by_id.insert(
                            article.article_id.clone(),
                            ArticleSummary { state, ..article },
                        );
                    }
                }
                Ok(FetchedSource::Unchanged { state }) => {
                    next_sources.push(source.clone());
                    next_states.insert(source.source_id.clone(), state);
                }
                Err(category) => {
                    next_sources.push(source.clone());
                    if let Some(state) = fetch_states.get(&source.source_id) {
                        next_states.insert(source.source_id.clone(), state.clone());
                    }
                    failures.push(SourceFailure {
                        source_id: source.source_id.clone(),
                        category,
                    });
                }
            }
        }

        let mut articles: Vec<ArticleSummary> = existing_by_id.into_values().collect();
        articles.sort_by(|left, right| {
            right
                .published_at
                .cmp(&left.published_at)
                .then_with(|| left.article_id.cmp(&right.article_id))
        });
        RefreshReport {
            sources: next_sources,
            articles,
            fetch_states: next_states,
            failures,
        }
    }

    async fn fetch_source(
        &self,
        source: &Source,
        prior: Option<&SourceFetchState>,
        fetched_at: OffsetDateTime,
    ) -> Result<FetchedSource, BackendErrorCategory> {
        let requested_url = prior
            .and_then(|state| state.final_url.as_deref())
            .or(source.feed_url.as_deref())
            .ok_or(BackendErrorCategory::Validation)?;
        let url = Url::parse(requested_url).map_err(|_| BackendErrorCategory::Validation)?;
        let mut request = self.client.get(url).header(ACCEPT, ACCEPT_VALUE);
        if let Some(prior) = prior {
            if let Some(etag) = prior.etag.as_deref() {
                request = request.header(IF_NONE_MATCH, etag);
            }
            if let Some(last_modified) = prior.last_modified.as_deref() {
                request = request.header(IF_MODIFIED_SINCE, last_modified);
            }
        }
        let response = request
            .send()
            .await
            .map_err(|error| map_request_error(&error))?;
        let status = response.status();
        let response_url = response.url().to_string();
        let etag = header_value(&response, ETAG);
        let last_modified = header_value(&response, LAST_MODIFIED);

        if status == StatusCode::NOT_MODIFIED {
            return Ok(FetchedSource::Unchanged {
                state: SourceFetchState {
                    etag: etag.or_else(|| prior.and_then(|state| state.etag.clone())),
                    last_modified: last_modified
                        .or_else(|| prior.and_then(|state| state.last_modified.clone())),
                    final_url: Some(response_url),
                },
            });
        }
        if !status.is_success() {
            return Err(map_status(status));
        }
        let bytes = response
            .bytes()
            .await
            .map_err(|_| BackendErrorCategory::NetworkFailure)?;
        let parser = parser::Builder::new()
            .base_uri(Some(response_url.as_str()))
            .build();
        let feed = parser
            .parse(bytes.as_ref())
            .map_err(|_| BackendErrorCategory::Validation)?;
        let source = merge_source(source, &feed);
        let articles = feed
            .entries
            .iter()
            .filter_map(|entry| article_from_entry(&source.source_id, entry, fetched_at))
            .collect();
        Ok(FetchedSource::Updated {
            source,
            articles,
            state: SourceFetchState {
                etag,
                last_modified,
                final_url: Some(response_url),
            },
        })
    }
}

fn unread_state() -> ArticleState {
    ArticleState {
        reading_state: ReadingState::Unread,
        read_later: false,
        starred: false,
        dismissed: false,
    }
}

fn merge_source(source: &Source, feed: &Feed) -> Source {
    let title = feed
        .title
        .as_ref()
        .map(|text| format_feed_text(text, TITLE_CHARS))
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| source.title.clone());
    let site_url = feed
        .links
        .iter()
        .find(|link| link.rel.as_deref() == Some("alternate"))
        .or_else(|| feed.links.first())
        .map(|link| link.href.clone())
        .filter(|href| is_http_url(href))
        .or_else(|| source.site_url.clone());
    let icon_url = feed
        .icon
        .as_ref()
        .map(|icon| icon.uri.clone())
        .filter(|uri| is_http_url(uri))
        .or_else(|| source.icon_url.clone());
    Source {
        source_id: source.source_id.clone(),
        title,
        site_url,
        feed_url: source.feed_url.clone(),
        icon_url,
    }
}

fn article_from_entry(
    source_id: &str,
    entry: &Entry,
    fetched_at: OffsetDateTime,
) -> Option<ArticleSummary> {
    let link = entry_url(&entry.links);
    let native_id = if entry.id.is_empty() {
        link.clone().unwrap_or_default()
    } else {
        entry.id.clone()
    };
    if native_id.is_empty() {
        return None;
    }
    let title = entry
        .title
        .as_ref()
        .map_or_else(String::new, |text| format_feed_text(text, TITLE_CHARS));
    if title.is_empty() {
        return None;
    }
    let excerpt = entry
        .content
        .as_ref()
        .and_then(|content| {
            content
                .body
                .as_deref()
                .filter(|body| !body.trim().is_empty())
                .map(|body| format_body_text(body, content.content_type.as_str(), EXCERPT_CHARS))
        })
        .or_else(|| {
            entry
                .summary
                .as_ref()
                .map(|text| format_feed_text(text, EXCERPT_CHARS))
        })
        .filter(|text| !text.is_empty());
    let published_at = entry
        .published
        .as_ref()
        .or(entry.updated.as_ref())
        .map_or_else(
            || format_timestamp(fetched_at.unix_timestamp(), fetched_at),
            |date| format_timestamp(date.timestamp().as_second(), fetched_at),
        );
    Some(ArticleSummary {
        article_id: article_id(source_id, &native_id),
        source_id: source_id.to_string(),
        title,
        published_at,
        excerpt,
        original_url: link.filter(|href| is_http_url(href)),
        state: unread_state(),
    })
}

fn article_id(source_id: &str, native_id: &str) -> String {
    let name = format!("calmcolumn:feed:{source_id}:{native_id}");
    Uuid::new_v5(&Uuid::NAMESPACE_URL, name.as_bytes()).to_string()
}

fn entry_url(links: &[Link]) -> Option<String> {
    links
        .iter()
        .find(|link| link.rel.as_deref() == Some("alternate"))
        .or_else(|| links.first())
        .map(|link| link.href.clone())
        .filter(|href| !href.is_empty())
}

fn format_feed_text(text: &Text, max_chars: usize) -> String {
    format_body_text(&text.content, text.content_type.as_str(), max_chars)
}

fn format_body_text(body: &str, content_type: &str, max_chars: usize) -> String {
    if content_type.eq_ignore_ascii_case("text/plain") {
        plain_text(body, max_chars)
    } else {
        html_to_plain_text(body, max_chars)
    }
}

fn format_timestamp(timestamp: i64, fallback: OffsetDateTime) -> String {
    OffsetDateTime::from_unix_timestamp(timestamp)
        .unwrap_or(fallback)
        .format(&Rfc3339)
        .unwrap_or_default()
}

fn is_http_url(value: &str) -> bool {
    Url::parse(value).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
}

fn header_value(response: &Response, name: HeaderName) -> Option<String> {
    response
        .headers()
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

fn map_request_error(error: &reqwest::Error) -> BackendErrorCategory {
    if error.is_timeout() && !error.is_connect() {
        BackendErrorCategory::NetworkFailure
    } else if error.is_connect() {
        BackendErrorCategory::Unreachable
    } else {
        BackendErrorCategory::NetworkFailure
    }
}

fn map_status(status: StatusCode) -> BackendErrorCategory {
    match status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => BackendErrorCategory::Unauthorized,
        StatusCode::NOT_FOUND => BackendErrorCategory::NotFound,
        StatusCode::REQUEST_TIMEOUT => BackendErrorCategory::NetworkFailure,
        StatusCode::TOO_MANY_REQUESTS => BackendErrorCategory::RateLimited,
        status if status.is_server_error() => BackendErrorCategory::Unavailable,
        _ => BackendErrorCategory::Validation,
    }
}

#[cfg(test)]
mod tests;
