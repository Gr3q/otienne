mod account;
mod metadata;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use rusqlite::{Connection, ErrorCode};

use crate::storage::{AppStorage, PendingSecretCleanup, StorageError, UserPreferences};
use crate::{AccountRef, SavedAccount};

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

fn open_connection(path: &Path) -> Result<Connection, StorageError> {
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

    fn delete_user_data(&self, account: &AccountRef) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let metadata = metadata::open(&self.root)?;
        let Some(local_id) = metadata::find_local_id(&metadata, account)? else {
            return Ok(());
        };
        account::delete_database(&self.root, &local_id)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;

    use super::*;
    use crate::storage::test_support::{account, saved_account, temporary_directory};

    #[test]
    fn sqlite_storage_persists_accounts_and_per_user_preferences() {
        let root = temporary_directory();
        let storage = SqliteAppStorage::new(root.clone());
        let maya = account("maya");
        let sam = account("sam");

        storage
            .save_accounts(&[saved_account("maya"), saved_account("sam")])
            .expect("save accounts");
        storage
            .set_preference(&maya, "show_read.feed", &serde_json::json!(true))
            .expect("set maya");
        storage
            .set_preference(&sam, "show_read.feed", &serde_json::json!(false))
            .expect("set sam");

        let reopened = SqliteAppStorage::new(root.clone());
        assert_eq!(
            reopened.load_accounts().expect("load accounts"),
            vec![saved_account("maya"), saved_account("sam")]
        );
        assert_eq!(
            reopened.load_preferences(&maya).expect("maya prefs"),
            UserPreferences {
                values: BTreeMap::from([("show_read.feed".to_string(), serde_json::json!(true))])
            }
        );
        assert_eq!(
            reopened.load_preferences(&sam).expect("sam prefs"),
            UserPreferences {
                values: BTreeMap::from([("show_read.feed".to_string(), serde_json::json!(false))])
            }
        );

        reopened.delete_user_data(&maya).expect("delete maya");
        assert_eq!(
            reopened.load_preferences(&maya).expect("maya removed"),
            UserPreferences::default()
        );
        assert_eq!(
            reopened.load_preferences(&sam).expect("sam kept"),
            UserPreferences {
                values: BTreeMap::from([("show_read.feed".to_string(), serde_json::json!(false))])
            }
        );

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn sqlite_storage_reports_corrupt_data() {
        let root = temporary_directory();
        fs::create_dir_all(&root).expect("create root");
        fs::write(root.join(METADATA_FILE), b"not a database").expect("write corrupt");
        let storage = SqliteAppStorage::new(root.clone());
        assert_eq!(
            storage.load_accounts().expect_err("corrupt metadata"),
            StorageError::InvalidData
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn sqlite_storage_persists_pending_secret_cleanups() {
        let root = temporary_directory();
        let storage = SqliteAppStorage::new(root.clone());
        let cleanup = PendingSecretCleanup {
            account: account("maya"),
            backend_kind: "greader".to_string(),
        };
        storage
            .save_pending_secret_cleanup(&cleanup)
            .expect("save pending cleanup");

        let reopened = SqliteAppStorage::new(root.clone());
        assert_eq!(
            reopened
                .load_pending_secret_cleanups()
                .expect("load pending cleanup"),
            vec![cleanup.clone()]
        );
        reopened
            .save_pending_secret_cleanup(&PendingSecretCleanup {
                account: cleanup.account.clone(),
                backend_kind: "local".to_string(),
            })
            .expect("replace pending cleanup");
        assert_eq!(
            reopened
                .load_pending_secret_cleanups()
                .expect("replaced pending cleanup"),
            vec![PendingSecretCleanup {
                account: cleanup.account.clone(),
                backend_kind: "local".to_string(),
            }]
        );
        reopened
            .delete_pending_secret_cleanup(&cleanup.account)
            .expect("delete pending cleanup");
        assert_eq!(
            reopened
                .load_pending_secret_cleanups()
                .expect("cleared pending cleanup")
                .len(),
            0
        );
        let _ = fs::remove_dir_all(root);
    }
}
