use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use otium_freshrss_auth::{FreshRssConnectionAccess, FreshRssSessionAccess};
use otium_reader_core::{
    AppStorage, ArticlePage, ArticleState, ArticleSummary, BackendError, BackendErrorCategory,
    BackendScope, FeedBackend, FeedQuery, FeedSnapshot, RefreshOutcome, Source, list_feed_page,
};
use reqwest::Client;
use uuid::Uuid;

mod api;
#[allow(clippy::all, clippy::pedantic)]
mod generated;

use api::OtiumClient;

const BACKEND_KIND: &str = "freshrss";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Clone, Copy, Debug, Default)]
struct RemoteCapabilities {
    delta_sync: bool,
}

struct SourceRemoval {
    source_id: String,
}

struct ArticleStateChange {
    article_id: String,
    state: ArticleState,
}

#[derive(Default)]
struct DeltaAccumulator {
    subscriptions_added: Vec<Source>,
    subscriptions_updated: Vec<Source>,
    subscriptions_removed: Vec<SourceRemoval>,
    content_added: Vec<ArticleSummary>,
    content_updated: Vec<ArticleSummary>,
    state_changed: Vec<ArticleStateChange>,
}

struct DeltaResult {
    accumulator: DeltaAccumulator,
    next_token: String,
}

#[derive(Debug)]
enum SubscriptionsFetch {
    NotModified,
    Full {
        sources: Vec<Source>,
        etag: Option<String>,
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

    fn otium_client(
        &self,
        connection: &FreshRssConnectionAccess,
    ) -> Result<OtiumClient, BackendError> {
        OtiumClient::new(&connection.base_url, &connection.token, self.client.clone())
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

    fn clear_pending_refresh_key(&self, scope: &BackendScope) -> Result<(), BackendError> {
        let Some(mut snapshot) = self.load_stored_snapshot(scope)? else {
            return Ok(());
        };
        if snapshot.pending_refresh_idempotency_key.take().is_none() {
            return Ok(());
        }
        self.save_snapshot(scope, &snapshot)
    }

    async fn fetch_capabilities(
        &self,
        client: &OtiumClient,
    ) -> Result<RemoteCapabilities, BackendError> {
        match client.capabilities().await {
            Ok(capabilities) => Ok(capabilities),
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
        client: &OtiumClient,
        previous: &FeedSnapshot,
        baseline_sync_token: Option<String>,
    ) -> Result<FeedSnapshot, BackendError> {
        let subscription_fetch = client
            .subscriptions(previous.subscriptions_etag.as_deref())
            .await?;
        let (sources, subscriptions_etag) = match subscription_fetch {
            SubscriptionsFetch::NotModified => (
                previous.sources.clone(),
                previous.subscriptions_etag.clone(),
            ),
            SubscriptionsFetch::Full { sources, etag } => (sources, etag),
        };
        let mut articles = client.articles().await?;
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
        client: &OtiumClient,
        previous: &FeedSnapshot,
        capabilities: RemoteCapabilities,
    ) -> Result<FeedSnapshot, BackendError> {
        let baseline = if capabilities.delta_sync {
            client.baseline_token().await?
        } else {
            None
        };
        self.fetch_snapshot(client, previous, baseline).await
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
        let client = self.otium_client(&connection)?;
        let capabilities = self.fetch_capabilities(&client).await?;
        let previous = self.load_stored_snapshot(scope)?;
        let idempotency_key = self.prepare_refresh_key(scope, previous.as_ref())?;
        let outcome = match client.refresh_with_outcome(&idempotency_key).await {
            Ok(outcome) => outcome,
            Err(failure) => {
                if failure.clear_pending_key {
                    self.clear_pending_refresh_key(scope)?;
                }
                return Err(failure.error);
            }
        };
        let snapshot = match previous.as_ref() {
            Some(previous_snapshot) if capabilities.delta_sync => {
                if let Some(sync_token) = previous_snapshot.sync_token.as_deref() {
                    match client.changes(sync_token).await {
                        Ok(result) => {
                            apply_delta(previous_snapshot, result.accumulator, result.next_token)
                        }
                        Err(error) if error.category == BackendErrorCategory::Conflict => {
                            self.fetch_full_snapshot(&client, previous_snapshot, capabilities)
                                .await?
                        }
                        Err(error) => return Err(error),
                    }
                } else {
                    self.fetch_full_snapshot(&client, previous_snapshot, capabilities)
                        .await?
                }
            }
            Some(previous_snapshot) => {
                self.fetch_full_snapshot(&client, previous_snapshot, capabilities)
                    .await?
            }
            None => {
                let empty = FeedSnapshot::default();
                self.fetch_full_snapshot(&client, &empty, capabilities)
                    .await?
            }
        };
        self.save_snapshot(scope, &snapshot)?;
        Ok(outcome)
    }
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

#[cfg(test)]
mod tests;
