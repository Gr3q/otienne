use std::collections::HashMap;
use std::sync::Mutex;

use crate::storage::{AppStorage, PendingSecretCleanup, StorageError, UserPreferences};
use crate::{AccountRef, FeedSnapshot, SavedAccount, SourceFetchState};

#[derive(Default)]
pub(crate) struct MemoryAppStorage {
    state: Mutex<MemoryStorageState>,
}

#[derive(Default)]
struct MemoryStorageState {
    accounts: Vec<SavedAccount>,
    active_account: Option<AccountRef>,
    pending_secret_cleanups: Vec<PendingSecretCleanup>,
    preferences: HashMap<AccountRef, UserPreferences>,
    feed_snapshots: HashMap<AccountRef, FeedSnapshot>,
    adapter_states: HashMap<AccountRef, HashMap<String, serde_json::Value>>,
    source_fetch_states: HashMap<AccountRef, HashMap<String, SourceFetchState>>,
}

impl MemoryAppStorage {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    fn state(&self) -> Result<std::sync::MutexGuard<'_, MemoryStorageState>, StorageError> {
        self.state.lock().map_err(|_| StorageError::Unavailable)
    }
}

impl AppStorage for MemoryAppStorage {
    fn load_accounts(&self) -> Result<Vec<SavedAccount>, StorageError> {
        Ok(self.state()?.accounts.clone())
    }

    fn save_accounts(&self, accounts: &[SavedAccount]) -> Result<(), StorageError> {
        self.state()?.accounts = accounts.to_vec();
        Ok(())
    }

    fn load_active_account(&self) -> Result<Option<AccountRef>, StorageError> {
        Ok(self.state()?.active_account.clone())
    }

    fn save_active_account(&self, account: Option<&AccountRef>) -> Result<(), StorageError> {
        self.state()?.active_account = account.cloned();
        Ok(())
    }

    fn load_pending_secret_cleanups(&self) -> Result<Vec<PendingSecretCleanup>, StorageError> {
        Ok(self.state()?.pending_secret_cleanups.clone())
    }

    fn save_pending_secret_cleanup(
        &self,
        cleanup: &PendingSecretCleanup,
    ) -> Result<(), StorageError> {
        let mut state = self.state()?;
        if let Some(existing) = state
            .pending_secret_cleanups
            .iter_mut()
            .find(|existing| existing.account == cleanup.account)
        {
            *existing = cleanup.clone();
        } else {
            state.pending_secret_cleanups.push(cleanup.clone());
        }
        Ok(())
    }

    fn delete_pending_secret_cleanup(&self, account: &AccountRef) -> Result<(), StorageError> {
        self.state()?
            .pending_secret_cleanups
            .retain(|cleanup| cleanup.account != *account);
        Ok(())
    }

    fn load_preferences(&self, account: &AccountRef) -> Result<UserPreferences, StorageError> {
        Ok(self
            .state()?
            .preferences
            .get(account)
            .cloned()
            .unwrap_or_default())
    }

    fn set_preference(
        &self,
        account: &AccountRef,
        key: &str,
        value: &serde_json::Value,
    ) -> Result<(), StorageError> {
        self.state()?
            .preferences
            .entry(account.clone())
            .or_default()
            .values
            .insert(key.to_string(), value.clone());
        Ok(())
    }

    fn load_feed_snapshot(
        &self,
        account: &AccountRef,
    ) -> Result<Option<FeedSnapshot>, StorageError> {
        Ok(self.state()?.feed_snapshots.get(account).cloned())
    }

    fn save_feed_snapshot(
        &self,
        account: &AccountRef,
        snapshot: &FeedSnapshot,
    ) -> Result<(), StorageError> {
        self.state()?
            .feed_snapshots
            .insert(account.clone(), snapshot.clone());
        Ok(())
    }

    fn load_adapter_state(
        &self,
        account: &AccountRef,
        key: &str,
    ) -> Result<Option<serde_json::Value>, StorageError> {
        Ok(self
            .state()?
            .adapter_states
            .get(account)
            .and_then(|states| states.get(key))
            .cloned())
    }

    fn save_adapter_state(
        &self,
        account: &AccountRef,
        key: &str,
        value: &serde_json::Value,
    ) -> Result<(), StorageError> {
        self.state()?
            .adapter_states
            .entry(account.clone())
            .or_default()
            .insert(key.to_string(), value.clone());
        Ok(())
    }

    fn load_source_fetch_states(
        &self,
        account: &AccountRef,
    ) -> Result<HashMap<String, SourceFetchState>, StorageError> {
        Ok(self
            .state()?
            .source_fetch_states
            .get(account)
            .cloned()
            .unwrap_or_default())
    }

    fn save_source_fetch_states(
        &self,
        account: &AccountRef,
        states: &HashMap<String, SourceFetchState>,
    ) -> Result<(), StorageError> {
        self.state()?
            .source_fetch_states
            .insert(account.clone(), states.clone());
        Ok(())
    }

    fn delete_user_data(&self, account: &AccountRef) -> Result<(), StorageError> {
        let mut state = self.state()?;
        state.preferences.remove(account);
        state.feed_snapshots.remove(account);
        state.adapter_states.remove(account);
        state.source_fetch_states.remove(account);
        Ok(())
    }
}
