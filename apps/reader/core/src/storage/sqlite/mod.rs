mod account;
mod metadata;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use rusqlite::{Connection, ErrorCode};

use crate::storage::{AppStorage, PendingSecretCleanup, StorageError, UserPreferences};
use crate::{AccountRef, SavedAccount};
use crate::{FeedSnapshot, SourceFetchState};

const METADATA_FILE: &str = "metadata.db";

pub struct SqliteAppStorage {
    root: PathBuf,
    lock: Mutex<()>,
}

impl SqliteAppStorage {
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            lock: Mutex::new(()),
        }
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, ()>, StorageError> {
        self.lock.lock().map_err(|_| StorageError::Unavailable)
    }
}

/// Opens a `SQLite` database with the application's standard connection pragmas.
///
/// # Errors
///
/// Returns a storage error when the file cannot be opened or configured.
pub fn open_connection(path: &Path) -> Result<Connection, StorageError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| StorageError::Io)?;
    }
    let connection = Connection::open(path).map_err(|error| map_sqlite_error(&error))?;
    connection
        .busy_timeout(Duration::from_secs(5))
        .map_err(|error| map_sqlite_error(&error))?;
    connection
        .execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;",
        )
        .map_err(|error| map_sqlite_error(&error))?;
    Ok(connection)
}

pub(crate) fn map_sqlite_error(error: &rusqlite::Error) -> StorageError {
    if matches!(
        error.sqlite_error_code(),
        Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt)
    ) {
        StorageError::InvalidData
    } else {
        StorageError::Io
    }
}

impl AppStorage for SqliteAppStorage {
    fn load_accounts(&self) -> Result<Vec<SavedAccount>, StorageError> {
        let _guard = self.lock()?;
        let connection = metadata::open(&self.root)?;
        metadata::load_accounts(&connection)
    }

    fn save_accounts(&self, accounts: &[SavedAccount]) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let mut connection = metadata::open(&self.root)?;
        metadata::save_accounts(&mut connection, accounts)
    }

    fn load_active_account(&self) -> Result<Option<AccountRef>, StorageError> {
        let _guard = self.lock()?;
        let connection = metadata::open(&self.root)?;
        metadata::load_active_account(&connection)
    }

    fn save_active_account(&self, account: Option<&AccountRef>) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let mut connection = metadata::open(&self.root)?;
        metadata::save_active_account(&mut connection, account)
    }

    fn load_pending_secret_cleanups(&self) -> Result<Vec<PendingSecretCleanup>, StorageError> {
        let _guard = self.lock()?;
        let connection = metadata::open(&self.root)?;
        metadata::load_pending_secret_cleanups(&connection)
    }

    fn save_pending_secret_cleanup(
        &self,
        cleanup: &PendingSecretCleanup,
    ) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let connection = metadata::open(&self.root)?;
        metadata::save_pending_secret_cleanup(&connection, cleanup)
    }

    fn delete_pending_secret_cleanup(&self, account: &AccountRef) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let connection = metadata::open(&self.root)?;
        metadata::delete_pending_secret_cleanup(&connection, account)
    }

    fn load_preferences(&self, account: &AccountRef) -> Result<UserPreferences, StorageError> {
        let _guard = self.lock()?;
        let metadata = metadata::open(&self.root)?;
        let Some(local_id) = metadata::find_local_id(&metadata, account)? else {
            return Ok(UserPreferences::default());
        };
        if !account::database_path(&self.root, &local_id).exists() {
            return Ok(UserPreferences::default());
        }
        let connection = account::open(&self.root, &local_id)?;
        account::load_preferences(&connection)
    }

    fn set_preference(
        &self,
        account: &AccountRef,
        key: &str,
        value: &serde_json::Value,
    ) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let metadata = metadata::open(&self.root)?;
        let local_id = metadata::require_local_id(&metadata, account)?;
        let connection = account::open(&self.root, &local_id)?;
        account::save_preference(&connection, key, value)
    }

    fn load_feed_snapshot(
        &self,
        account: &AccountRef,
    ) -> Result<Option<FeedSnapshot>, StorageError> {
        let _guard = self.lock()?;
        let metadata = metadata::open(&self.root)?;
        let Some(local_id) = metadata::find_local_id(&metadata, account)? else {
            return Ok(None);
        };
        if !account::database_path(&self.root, &local_id).exists() {
            return Ok(None);
        }
        let connection = account::open(&self.root, &local_id)?;
        account::load_feed_snapshot(&connection)
    }

    fn save_feed_snapshot(
        &self,
        account: &AccountRef,
        snapshot: &FeedSnapshot,
    ) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let metadata = metadata::open(&self.root)?;
        let local_id = metadata::require_local_id(&metadata, account)?;
        let connection = account::open(&self.root, &local_id)?;
        account::save_feed_snapshot(&connection, snapshot)
    }

    fn load_adapter_state(
        &self,
        account: &AccountRef,
        key: &str,
    ) -> Result<Option<serde_json::Value>, StorageError> {
        let _guard = self.lock()?;
        let metadata = metadata::open(&self.root)?;
        let Some(local_id) = metadata::find_local_id(&metadata, account)? else {
            return Ok(None);
        };
        if !account::database_path(&self.root, &local_id).exists() {
            return Ok(None);
        }
        let connection = account::open(&self.root, &local_id)?;
        account::load_adapter_state(&connection, key)
    }

    fn save_adapter_state(
        &self,
        account: &AccountRef,
        key: &str,
        value: &serde_json::Value,
    ) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let metadata = metadata::open(&self.root)?;
        let local_id = metadata::require_local_id(&metadata, account)?;
        let connection = account::open(&self.root, &local_id)?;
        account::save_adapter_state(&connection, key, value)
    }

    fn load_source_fetch_states(
        &self,
        account: &AccountRef,
    ) -> Result<HashMap<String, SourceFetchState>, StorageError> {
        let _guard = self.lock()?;
        let metadata = metadata::open(&self.root)?;
        let Some(local_id) = metadata::find_local_id(&metadata, account)? else {
            return Ok(HashMap::new());
        };
        if !account::database_path(&self.root, &local_id).exists() {
            return Ok(HashMap::new());
        }
        let connection = account::open(&self.root, &local_id)?;
        account::load_source_fetch_states(&connection)
    }

    fn save_source_fetch_states(
        &self,
        account: &AccountRef,
        states: &HashMap<String, SourceFetchState>,
    ) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let metadata = metadata::open(&self.root)?;
        let local_id = metadata::require_local_id(&metadata, account)?;
        let connection = account::open(&self.root, &local_id)?;
        account::save_source_fetch_states(&connection, states)
    }

    fn delete_user_data(&self, account: &AccountRef) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let metadata = metadata::open(&self.root)?;
        let local_id = metadata::find_local_id(&metadata, account)?;
        if let Some(local_id) = local_id {
            account::delete_database(&self.root, &local_id)?;
        }
        metadata::scrub_snapshots(&self.root, account)
    }
}

#[cfg(test)]
mod tests;
