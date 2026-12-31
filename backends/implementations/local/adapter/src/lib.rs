use std::sync::Arc;

use async_trait::async_trait;
use otium_reader_core::{
    AppStorage, ArticlePage, BackendError, BackendErrorCategory, BackendScope, FeedBackend,
    FeedQuery, FeedSnapshot, Source, list_feed_page,
};

const BACKEND_KIND: &str = "local";
const FIXTURE: &str = include_str!("../fixtures/feed.json");

pub struct LocalBackendAdapter {
    storage: Arc<dyn AppStorage>,
    seed_fixture: Option<FeedSnapshot>,
}

impl LocalBackendAdapter {
    /// Creates the local read adapter, optionally seeding empty accounts from the bundled development fixture.
    ///
    /// # Errors
    ///
    /// Returns `internal` when the bundled fixture cannot be parsed.
    pub fn new(storage: Arc<dyn AppStorage>, seed_fixture: bool) -> Result<Self, BackendError> {
        let seed_fixture = if seed_fixture {
            Some(
                serde_json::from_str(FIXTURE)
                    .map_err(|_| BackendError::new(BackendErrorCategory::Internal))?,
            )
        } else {
            None
        };
        Ok(Self {
            storage,
            seed_fixture,
        })
    }

    fn load_or_seed_snapshot(&self, scope: &BackendScope) -> Result<FeedSnapshot, BackendError> {
        if let Some(snapshot) = self
            .storage
            .load_feed_snapshot(&scope.account)
            .map_err(map_storage)?
        {
            return Ok(snapshot);
        }
        let snapshot = self.seed_fixture.clone().unwrap_or_default();
        if !snapshot.sources.is_empty() || !snapshot.articles.is_empty() {
            self.storage
                .save_feed_snapshot(&scope.account, &snapshot)
                .map_err(map_storage)?;
        }
        Ok(snapshot)
    }
}

#[async_trait]
impl FeedBackend for LocalBackendAdapter {
    fn backend_kind(&self) -> &'static str {
        BACKEND_KIND
    }

    async fn list_sources(&self, scope: &BackendScope) -> Result<Vec<Source>, BackendError> {
        Ok(self.load_or_seed_snapshot(scope)?.sources)
    }

    async fn list_feed(
        &self,
        scope: &BackendScope,
        query: &FeedQuery,
    ) -> Result<ArticlePage, BackendError> {
        let snapshot = self.load_or_seed_snapshot(scope)?;
        list_feed_page(&snapshot, query)
    }

    async fn ensure_initial_snapshot(&self, scope: &BackendScope) -> Result<(), BackendError> {
        let _snapshot = self.load_or_seed_snapshot(scope)?;
        Ok(())
    }

    async fn refresh(&self, scope: &BackendScope) -> Result<(), BackendError> {
        let _snapshot = self.load_or_seed_snapshot(scope)?;
        Ok(())
    }
}

fn map_storage(_error: otium_reader_core::StorageError) -> BackendError {
    BackendError::new(BackendErrorCategory::StorageUnavailable)
}

#[cfg(test)]
mod tests;
