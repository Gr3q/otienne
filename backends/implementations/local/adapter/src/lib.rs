use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use otium_reader_core::{
    AppStorage, ArticlePage, BackendError, BackendErrorCategory, BackendScope, FeedBackend,
    FeedQuery, FeedSnapshot, RefreshFailure, RefreshOutcome, Source, SourceFetchState,
    list_feed_page,
};
use otium_self_hosted_core::FeedRefresher;
use serde::Deserialize;

const BACKEND_KIND: &str = "local";
const FIXTURE: &str = include_str!("../fixtures/feed.json");

#[derive(Deserialize)]
struct Fixture {
    sources: Vec<Source>,
}

pub struct LocalBackendAdapter {
    storage: Arc<dyn AppStorage>,
    seed_sources: Vec<Source>,
    refresher: FeedRefresher,
}

impl LocalBackendAdapter {
    /// Creates the local read adapter, optionally seeding empty accounts with the bundled development sources.
    ///
    /// # Errors
    ///
    /// Returns an error when the bundled fixture or HTTP client cannot be initialized.
    pub fn new(storage: Arc<dyn AppStorage>, seed_fixture: bool) -> Result<Self, BackendError> {
        let seed_sources = if seed_fixture {
            let fixture: Fixture = serde_json::from_str(FIXTURE)
                .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?;
            fixture.sources
        } else {
            Vec::new()
        };
        Self::with_seed_sources(storage, seed_sources)
    }

    fn with_seed_sources(
        storage: Arc<dyn AppStorage>,
        seed_sources: Vec<Source>,
    ) -> Result<Self, BackendError> {
        Ok(Self {
            storage,
            seed_sources,
            refresher: FeedRefresher::new()?,
        })
    }

    fn load_stored_snapshot(
        &self,
        scope: &BackendScope,
    ) -> Result<Option<FeedSnapshot>, BackendError> {
        self.storage
            .load_feed_snapshot(&scope.account)
            .map_err(map_storage)
    }

    fn load_snapshot(&self, scope: &BackendScope) -> Result<FeedSnapshot, BackendError> {
        Ok(self
            .load_stored_snapshot(scope)?
            .unwrap_or_else(|| FeedSnapshot {
                sources: self.seed_sources.clone(),
                articles: Vec::new(),
                ..FeedSnapshot::default()
            }))
    }

    fn save_snapshot(
        &self,
        scope: &BackendScope,
        snapshot: &FeedSnapshot,
    ) -> Result<(), BackendError> {
        self.storage
            .save_feed_snapshot(&scope.account, snapshot)
            .map_err(map_storage)
    }

    fn load_fetch_states(
        &self,
        scope: &BackendScope,
    ) -> Result<HashMap<String, SourceFetchState>, BackendError> {
        self.storage
            .load_source_fetch_states(&scope.account)
            .map_err(map_storage)
    }

    fn save_fetch_states(
        &self,
        scope: &BackendScope,
        states: &HashMap<String, SourceFetchState>,
    ) -> Result<(), BackendError> {
        self.storage
            .save_source_fetch_states(&scope.account, states)
            .map_err(map_storage)
    }

    async fn run_refresh(
        &self,
        scope: &BackendScope,
        snapshot: &FeedSnapshot,
    ) -> Result<RefreshOutcome, BackendError> {
        if snapshot.sources.is_empty() {
            let mut initialized = snapshot.clone();
            initialized.initialized = true;
            self.save_snapshot(scope, &initialized)?;
            return Ok(RefreshOutcome::default());
        }
        let fetch_states = self.load_fetch_states(scope)?;
        let report = self
            .refresher
            .refresh(&snapshot.sources, &snapshot.articles, &fetch_states)
            .await;
        if report.failures.len() == snapshot.sources.len() {
            let category = report
                .failures
                .first()
                .map_or(BackendErrorCategory::Unavailable, |failure| {
                    failure.category
                });
            return Err(BackendError::new(category));
        }
        let updated = FeedSnapshot {
            sources: report.sources,
            articles: report.articles,
            initialized: true,
            ..FeedSnapshot::default()
        };
        self.save_snapshot(scope, &updated)?;
        self.save_fetch_states(scope, &report.fetch_states)?;
        let failures = report
            .failures
            .into_iter()
            .map(|failure| RefreshFailure {
                source_id: Some(failure.source_id),
                category: failure.category,
            })
            .collect();
        Ok(RefreshOutcome { failures })
    }
}

#[async_trait]
impl FeedBackend for LocalBackendAdapter {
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
        let snapshot = self.load_snapshot(scope)?;
        list_feed_page(&snapshot, query)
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
        let snapshot = FeedSnapshot {
            sources: self.seed_sources.clone(),
            articles: Vec::new(),
            ..FeedSnapshot::default()
        };
        self.run_refresh(scope, &snapshot).await
    }

    async fn refresh(&self, scope: &BackendScope) -> Result<RefreshOutcome, BackendError> {
        let snapshot = self.load_snapshot(scope)?;
        self.run_refresh(scope, &snapshot).await
    }
}

fn map_storage(_error: otium_reader_core::StorageError) -> BackendError {
    BackendError::new(BackendErrorCategory::StorageUnavailable)
}

#[cfg(test)]
mod tests;
