use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, ErrorCode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{AccountRef, AuthError, AuthErrorCategory, SavedAccount};

const METADATA_FILE: &str = "metadata.db";
const METADATA_SCHEMA_VERSION: i64 = 1;
const ACCOUNT_SCHEMA_VERSION: i64 = 1;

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

    /// Deletes all local user data for one account.
    ///
    /// # Errors
    ///
    /// Returns an error when local user data cannot be removed.
    fn delete_user_data(&self, account: &AccountRef) -> Result<(), StorageError>;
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
}

#[derive(Default)]
pub struct SessionSecretStore {
    secrets: Mutex<HashMap<SecretKey, Vec<u8>>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct SecretKey {
    account: AccountRef,
    key: String,
}

impl SecretKey {
    fn new(account: &AccountRef, key: &str) -> Self {
        Self {
            account: account.clone(),
            key: key.to_string(),
        }
    }
}

impl SessionSecretStore {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl SecretStore for SessionSecretStore {
    fn read(&self, account: &AccountRef, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        let secrets = self.secrets.lock().map_err(|_| StorageError::Unavailable)?;
        Ok(secrets.get(&SecretKey::new(account, key)).cloned())
    }

    fn write(&self, account: &AccountRef, key: &str, value: &[u8]) -> Result<(), StorageError> {
        let mut secrets = self.secrets.lock().map_err(|_| StorageError::Unavailable)?;
        secrets.insert(SecretKey::new(account, key), value.to_vec());
        Ok(())
    }

    fn delete(&self, account: &AccountRef, key: &str) -> Result<(), StorageError> {
        let mut secrets = self.secrets.lock().map_err(|_| StorageError::Unavailable)?;
        secrets.remove(&SecretKey::new(account, key));
        Ok(())
    }

    fn delete_all(&self, account: &AccountRef) -> Result<(), StorageError> {
        let mut secrets = self.secrets.lock().map_err(|_| StorageError::Unavailable)?;
        secrets.retain(|secret, _| &secret.account != account);
        Ok(())
    }
}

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

    fn metadata_path(&self) -> PathBuf {
        self.root.join(METADATA_FILE)
    }

    fn account_database_path(&self, local_id: &str) -> PathBuf {
        self.root.join("accounts").join(format!("{local_id}.db"))
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, ()>, StorageError> {
        self.lock.lock().map_err(|_| StorageError::Unavailable)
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

    fn schema_version(connection: &Connection) -> Result<i64, StorageError> {
        connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .map_err(|error| map_sqlite_error(&error))
    }

    fn open_metadata(&self) -> Result<Connection, StorageError> {
        let connection = Self::open_connection(&self.metadata_path())?;
        match Self::schema_version(&connection)? {
            0 => {
                connection
                    .execute_batch(
                        "CREATE TABLE accounts (
                            connection_id TEXT NOT NULL,
                            user_id TEXT NOT NULL,
                            local_id TEXT NOT NULL UNIQUE,
                            service_id TEXT NOT NULL,
                            backend_kind TEXT NOT NULL,
                            display_address TEXT NOT NULL,
                            identity_json TEXT NOT NULL,
                            created_at INTEGER NOT NULL,
                            PRIMARY KEY (connection_id, user_id)
                        ) STRICT;
                        PRAGMA user_version = 1;",
                    )
                    .map_err(|error| map_sqlite_error(&error))?;
            }
            METADATA_SCHEMA_VERSION => {}
            _ => return Err(StorageError::InvalidData),
        }
        Ok(connection)
    }

    fn open_account_database(&self, local_id: &str) -> Result<Connection, StorageError> {
        let path = self.account_database_path(local_id);
        let connection = Self::open_connection(&path)?;
        match Self::schema_version(&connection)? {
            0 => {
                connection
                    .execute_batch(
                        "CREATE TABLE preferences (
                            key TEXT PRIMARY KEY,
                            value_json TEXT NOT NULL
                        ) STRICT;
                        PRAGMA user_version = 1;",
                    )
                    .map_err(|error| map_sqlite_error(&error))?;
            }
            ACCOUNT_SCHEMA_VERSION => {}
            _ => return Err(StorageError::InvalidData),
        }
        Ok(connection)
    }

    fn find_local_id(
        connection: &Connection,
        account: &AccountRef,
    ) -> Result<Option<String>, StorageError> {
        let mut statement = connection
            .prepare(
                "SELECT local_id FROM accounts
                 WHERE connection_id = ?1 AND user_id = ?2",
            )
            .map_err(|error| map_sqlite_error(&error))?;
        let mut rows = statement
            .query((&account.connection_id.0, &account.user_id))
            .map_err(|error| map_sqlite_error(&error))?;
        match rows.next().map_err(|error| map_sqlite_error(&error))? {
            Some(row) => Ok(Some(row.get(0).map_err(|error| map_sqlite_error(&error))?)),
            None => Ok(None),
        }
    }

    fn require_local_id(
        connection: &Connection,
        account: &AccountRef,
    ) -> Result<String, StorageError> {
        Self::find_local_id(connection, account)?.ok_or(StorageError::InvalidData)
    }
}

fn map_sqlite_error(error: &rusqlite::Error) -> StorageError {
    if matches!(
        error.sqlite_error_code(),
        Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt)
    ) {
        StorageError::InvalidData
    } else {
        StorageError::Io
    }
}

fn now_nanos() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| {
            i64::try_from(duration.as_nanos()).unwrap_or(i64::MAX)
        })
}

impl AppStorage for SqliteAppStorage {
    fn load_accounts(&self) -> Result<Vec<SavedAccount>, StorageError> {
        let _guard = self.lock()?;
        let connection = self.open_metadata()?;
        let mut statement = connection
            .prepare(
                "SELECT connection_id, user_id, service_id, backend_kind,
                        display_address, identity_json
                 FROM accounts
                 ORDER BY created_at, local_id",
            )
            .map_err(|error| map_sqlite_error(&error))?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                ))
            })
            .map_err(|error| map_sqlite_error(&error))?;
        let mut accounts = Vec::new();
        for row in rows {
            let (connection_id, user_id, service_id, backend_kind, display_address, identity_json) =
                row.map_err(|error| map_sqlite_error(&error))?;
            let identity =
                serde_json::from_str(&identity_json).map_err(|_| StorageError::InvalidData)?;
            accounts.push(SavedAccount {
                account: AccountRef {
                    connection_id: crate::ConnectionId(connection_id),
                    user_id,
                },
                service_id,
                backend_kind,
                display_address,
                identity,
                has_stored_access: false,
            });
        }
        Ok(accounts)
    }

    fn save_accounts(&self, accounts: &[SavedAccount]) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let mut connection = self.open_metadata()?;
        let transaction = connection
            .transaction()
            .map_err(|error| map_sqlite_error(&error))?;
        let mut existing = HashMap::new();
        {
            let mut statement = transaction
                .prepare("SELECT connection_id, user_id, local_id FROM accounts")
                .map_err(|error| map_sqlite_error(&error))?;
            let rows = statement
                .query_map([], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                })
                .map_err(|error| map_sqlite_error(&error))?;
            for row in rows {
                let (connection_id, user_id, local_id) =
                    row.map_err(|error| map_sqlite_error(&error))?;
                existing.insert((connection_id, user_id), local_id);
            }
        }
        transaction
            .execute("DELETE FROM accounts", [])
            .map_err(|error| map_sqlite_error(&error))?;
        for account in accounts {
            let key = (
                account.account.connection_id.0.clone(),
                account.account.user_id.clone(),
            );
            let local_id = existing
                .remove(&key)
                .unwrap_or_else(|| Uuid::now_v7().to_string());
            let identity_json =
                serde_json::to_string(&account.identity).map_err(|_| StorageError::InvalidData)?;
            transaction
                .execute(
                    "INSERT INTO accounts (
                        connection_id, user_id, local_id, service_id, backend_kind,
                        display_address, identity_json, created_at
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    rusqlite::params![
                        account.account.connection_id.0,
                        account.account.user_id,
                        local_id,
                        account.service_id,
                        account.backend_kind,
                        account.display_address,
                        identity_json,
                        now_nanos(),
                    ],
                )
                .map_err(|error| map_sqlite_error(&error))?;
        }
        transaction
            .commit()
            .map_err(|error| map_sqlite_error(&error))
    }

    fn load_preferences(&self, account: &AccountRef) -> Result<UserPreferences, StorageError> {
        let _guard = self.lock()?;
        let metadata = self.open_metadata()?;
        let Some(local_id) = Self::find_local_id(&metadata, account)? else {
            return Ok(UserPreferences::default());
        };
        let database_path = self.account_database_path(&local_id);
        if !database_path.exists() {
            return Ok(UserPreferences::default());
        }
        let connection = self.open_account_database(&local_id)?;
        let mut statement = connection
            .prepare("SELECT key, value_json FROM preferences")
            .map_err(|error| map_sqlite_error(&error))?;
        let rows = statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|error| map_sqlite_error(&error))?;
        let mut preferences = UserPreferences::default();
        for row in rows {
            let (key, value_json) = row.map_err(|error| map_sqlite_error(&error))?;
            let value = serde_json::from_str(&value_json).map_err(|_| StorageError::InvalidData)?;
            preferences.values.insert(key, value);
        }
        Ok(preferences)
    }

    fn set_preference(
        &self,
        account: &AccountRef,
        key: &str,
        value: &serde_json::Value,
    ) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let metadata = self.open_metadata()?;
        let local_id = Self::require_local_id(&metadata, account)?;
        let connection = self.open_account_database(&local_id)?;
        let value_json = serde_json::to_string(value).map_err(|_| StorageError::InvalidData)?;
        connection
            .execute(
                "INSERT INTO preferences (key, value_json) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
                rusqlite::params![key, value_json],
            )
            .map_err(|error| map_sqlite_error(&error))?;
        Ok(())
    }

    fn delete_user_data(&self, account: &AccountRef) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let metadata = self.open_metadata()?;
        let Some(local_id) = Self::find_local_id(&metadata, account)? else {
            return Ok(());
        };
        let database_path = self.account_database_path(&local_id);
        for path in [
            database_path.clone(),
            PathBuf::from(format!("{}-wal", database_path.display())),
            PathBuf::from(format!("{}-shm", database_path.display())),
        ] {
            match fs::remove_file(path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Err(StorageError::Io),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) struct MemoryAppStorage {
    state: Mutex<MemoryStorageState>,
}

#[cfg(test)]
#[derive(Default)]
struct MemoryStorageState {
    accounts: Vec<SavedAccount>,
    preferences: HashMap<AccountRef, UserPreferences>,
}

#[cfg(test)]
impl Default for MemoryAppStorage {
    fn default() -> Self {
        Self {
            state: Mutex::new(MemoryStorageState::default()),
        }
    }
}

#[cfg(test)]
impl MemoryAppStorage {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    fn state(&self) -> Result<std::sync::MutexGuard<'_, MemoryStorageState>, StorageError> {
        self.state.lock().map_err(|_| StorageError::Unavailable)
    }
}

#[cfg(test)]
impl AppStorage for MemoryAppStorage {
    fn load_accounts(&self) -> Result<Vec<SavedAccount>, StorageError> {
        Ok(self.state()?.accounts.clone())
    }

    fn save_accounts(&self, accounts: &[SavedAccount]) -> Result<(), StorageError> {
        self.state()?.accounts = accounts
            .iter()
            .cloned()
            .map(|mut account| {
                account.has_stored_access = false;
                account
            })
            .collect();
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

    fn delete_user_data(&self, account: &AccountRef) -> Result<(), StorageError> {
        self.state()?.preferences.remove(account);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;
    use crate::{ConnectionId, UserIdentity};

    static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    fn temporary_directory() -> PathBuf {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        std::env::temp_dir().join(format!(
            "otium-storage-test-{}-{nanos}-{sequence}",
            std::process::id()
        ))
    }

    fn account(user_id: &str) -> AccountRef {
        AccountRef {
            connection_id: ConnectionId("greader:https://reader.example".to_string()),
            user_id: user_id.to_string(),
        }
    }

    fn saved_account(user_id: &str) -> SavedAccount {
        SavedAccount {
            account: account(user_id),
            service_id: "freshrss-greader".to_string(),
            backend_kind: "greader".to_string(),
            display_address: "https://reader.example".to_string(),
            identity: UserIdentity {
                user_id: user_id.to_string(),
                display_name: Some(user_id.to_string()),
                username: Some(user_id.to_string()),
                avatar: None,
            },
            has_stored_access: false,
        }
    }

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
    fn session_secret_store_scopes_secrets_by_account_and_key() {
        let secrets = SessionSecretStore::new();
        let maya = account("maya");
        let sam = account("sam");

        secrets
            .write(&maya, "credentials", b"maya-secret")
            .expect("maya");
        secrets
            .write(&sam, "credentials", b"sam-secret")
            .expect("sam");
        assert_eq!(
            secrets.read(&maya, "credentials").expect("maya read"),
            Some(b"maya-secret".to_vec())
        );
        secrets.delete_all(&maya).expect("delete maya");
        assert_eq!(secrets.read(&maya, "credentials").expect("maya gone"), None);
        assert_eq!(
            secrets.read(&sam, "credentials").expect("sam kept"),
            Some(b"sam-secret".to_vec())
        );
    }
}
