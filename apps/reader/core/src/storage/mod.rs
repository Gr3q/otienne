use std::collections::{BTreeMap, HashMap};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{
    AccountRef, AuthError, AuthErrorCategory, FeedSnapshot, SavedAccount, SourceFetchState,
};

#[cfg(test)]
mod memory;
mod migrations;
mod secrets;
mod sqlite;
#[cfg(test)]
pub(crate) mod test_support;

#[cfg(test)]
pub(crate) use memory::MemoryAppStorage;
pub use migrations::migrate_database;
pub use secrets::{
    KeyringSecretStore, PlatformStoreAvailability, SessionSecretStore, secret_store_or_session,
    secret_store_or_session_with, secret_store_or_session_with_modifiers,
    secret_store_with_platform,
};
pub use sqlite::{SqliteAppStorage, open_connection as open_sqlite_connection};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageError {
    Unavailable,
    Io,
    InvalidData,
}

impl fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::Unavailable => "storage is unavailable",
            Self::Io => "storage read or write failed",
            Self::InvalidData => "stored data is invalid",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for StorageError {}

impl From<StorageError> for AuthError {
    fn from(_error: StorageError) -> Self {
        Self::new(AuthErrorCategory::Internal)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct UserPreferences {
    pub values: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingSecretCleanup {
    pub account: AccountRef,
    pub backend_kind: String,
}

pub trait AppStorage: Send + Sync {
    /// Loads non-secret saved-account metadata.
    ///
    /// # Errors
    ///
    /// Returns an error when stored data cannot be read or understood.
    fn load_accounts(&self) -> Result<Vec<SavedAccount>, StorageError>;

    /// Replaces the stored non-secret saved-account metadata.
    ///
    /// # Errors
    ///
    /// Returns an error when the accounts cannot be written.
    fn save_accounts(&self, accounts: &[SavedAccount]) -> Result<(), StorageError>;

    /// Loads the persisted active-account selection.
    ///
    /// # Errors
    ///
    /// Returns an error when the active selection cannot be read or understood.
    fn load_active_account(&self) -> Result<Option<AccountRef>, StorageError>;

    /// Replaces or clears the persisted active-account selection.
    ///
    /// # Errors
    ///
    /// Returns an error when the active selection cannot be written.
    fn save_active_account(&self, account: Option<&AccountRef>) -> Result<(), StorageError>;

    /// Loads local preferences for one account.
    ///
    /// # Errors
    ///
    /// Returns an error when stored preferences cannot be read or understood.
    fn load_preferences(&self, account: &AccountRef) -> Result<UserPreferences, StorageError>;

    /// Sets one local preference value for an account.
    ///
    /// # Errors
    ///
    /// Returns an error when preferences cannot be written.
    fn set_preference(
        &self,
        account: &AccountRef,
        key: &str,
        value: &serde_json::Value,
    ) -> Result<(), StorageError>;

    /// Loads the cached feed snapshot for one account.
    ///
    /// # Errors
    ///
    /// Returns an error when stored data cannot be read or understood.
    fn load_feed_snapshot(
        &self,
        account: &AccountRef,
    ) -> Result<Option<FeedSnapshot>, StorageError>;

    /// Replaces the cached feed snapshot for one account.
    ///
    /// # Errors
    ///
    /// Returns an error when the snapshot cannot be written.
    fn save_feed_snapshot(
        &self,
        account: &AccountRef,
        snapshot: &FeedSnapshot,
    ) -> Result<(), StorageError>;

    /// Loads adapter-private state for one account.
    ///
    /// # Errors
    ///
    /// Returns an error when stored data cannot be read or understood.
    fn load_adapter_state(
        &self,
        account: &AccountRef,
        key: &str,
    ) -> Result<Option<serde_json::Value>, StorageError>;

    /// Stores adapter-private state for one account.
    ///
    /// # Errors
    ///
    /// Returns an error when the state cannot be written.
    fn save_adapter_state(
        &self,
        account: &AccountRef,
        key: &str,
        value: &serde_json::Value,
    ) -> Result<(), StorageError>;

    /// Loads cached HTTP fetch state for one account's sources.
    ///
    /// # Errors
    ///
    /// Returns an error when stored data cannot be read or understood.
    fn load_source_fetch_states(
        &self,
        account: &AccountRef,
    ) -> Result<HashMap<String, SourceFetchState>, StorageError>;

    /// Replaces cached HTTP fetch state for one account's sources.
    ///
    /// # Errors
    ///
    /// Returns an error when the fetch state cannot be written.
    fn save_source_fetch_states(
        &self,
        account: &AccountRef,
        states: &HashMap<String, SourceFetchState>,
    ) -> Result<(), StorageError>;

    /// Deletes all local user data for one account.
    ///
    /// # Errors
    ///
    /// Returns an error when local user data cannot be removed.
    fn delete_user_data(&self, account: &AccountRef) -> Result<(), StorageError>;

    /// Loads accounts whose provider-held secrets still need cleanup.
    ///
    /// # Errors
    ///
    /// Returns an error when pending cleanup entries cannot be read.
    fn load_pending_secret_cleanups(&self) -> Result<Vec<PendingSecretCleanup>, StorageError>;

    /// Adds or replaces a pending provider secret cleanup entry.
    ///
    /// # Errors
    ///
    /// Returns an error when the pending cleanup entry cannot be written.
    fn save_pending_secret_cleanup(
        &self,
        cleanup: &PendingSecretCleanup,
    ) -> Result<(), StorageError>;

    /// Removes a pending provider secret cleanup entry.
    ///
    /// # Errors
    ///
    /// Returns an error when the pending cleanup entry cannot be removed.
    fn delete_pending_secret_cleanup(&self, account: &AccountRef) -> Result<(), StorageError>;
}

pub trait SecretStore: Send + Sync {
    /// Reads a provider-held secret for one account.
    ///
    /// # Errors
    ///
    /// Returns an error when the secret store is unavailable.
    fn read(&self, account: &AccountRef, key: &str) -> Result<Option<Vec<u8>>, StorageError>;

    /// Stores a provider-held secret for one account.
    ///
    /// # Errors
    ///
    /// Returns an error when the secret store is unavailable.
    fn write(&self, account: &AccountRef, key: &str, value: &[u8]) -> Result<(), StorageError>;

    /// Deletes one provider-held secret for an account.
    ///
    /// # Errors
    ///
    /// Returns an error when the secret store is unavailable.
    fn delete(&self, account: &AccountRef, key: &str) -> Result<(), StorageError>;

    /// Deletes all provider-held secrets for an account.
    ///
    /// # Errors
    ///
    /// Returns an error when the secret store is unavailable.
    fn delete_all(&self, account: &AccountRef) -> Result<(), StorageError>;

    /// Deletes persistent provider-held secrets for an account without clearing current-session secrets.
    ///
    /// # Errors
    ///
    /// Returns an error when the persistent secret store is unavailable.
    fn delete_persisted_all(&self, account: &AccountRef) -> Result<(), StorageError>;

    /// Returns whether the store is backed by a supported persistent platform store.
    fn supports_persistent_storage(&self) -> bool;

    /// Returns whether writes are stored outside the current session.
    fn persists_writes(&self) -> bool;
}
