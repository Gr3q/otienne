use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use keyring_core::{CredentialStore, Entry};
use rusqlite::{Connection, ErrorCode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{AccountRef, AuthError, AuthErrorCategory, SavedAccount};

const METADATA_FILE: &str = "metadata.db";
const METADATA_SCHEMA_VERSION: i64 = 4;
const ACCOUNT_SCHEMA_VERSION: i64 = 1;
const KEYRING_SERVICE: &str = "dev.otium.reader";
const KEYRING_PROBE_SERVICE: &str = "dev.otium.reader.probe";
const KEYRING_PROBE_USER: &str = "capability";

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

type EntryModifiers = Vec<(String, String)>;

fn owned_modifiers(modifiers: &[(&str, &str)]) -> EntryModifiers {
    modifiers
        .iter()
        .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
        .collect()
}

pub struct KeyringSecretStore {
    store: Arc<CredentialStore>,
    lock: Mutex<()>,
    modifiers: EntryModifiers,
}

impl KeyringSecretStore {
    fn new(store: Arc<CredentialStore>, modifiers: EntryModifiers) -> Self {
        Self {
            store,
            lock: Mutex::new(()),
            modifiers,
        }
    }

    /// Opens a persistent keyring-backed secret store after verifying it can write, read, and delete.
    ///
    /// # Errors
    ///
    /// Returns an error when the credential store is unavailable or fails the capability probe.
    pub fn open(store: Arc<CredentialStore>) -> Result<Self, StorageError> {
        Self::open_with_modifiers(store, &[])
    }

    /// Opens a persistent keyring-backed secret store with per-entry store modifiers.
    ///
    /// # Errors
    ///
    /// Returns an error when the credential store is unavailable or fails the capability probe.
    pub fn open_with_modifiers(
        store: Arc<CredentialStore>,
        modifiers: &[(&str, &str)],
    ) -> Result<Self, StorageError> {
        let secrets = Self::new(store, owned_modifiers(modifiers));
        secrets.probe()?;
        Ok(secrets)
    }

    fn probe(&self) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let value = b"otium-secret-store-probe";
        let entry = self.entry(KEYRING_PROBE_SERVICE, KEYRING_PROBE_USER)?;
        entry
            .set_secret(value)
            .map_err(|error| map_keyring_error(&error))?;
        let read = entry.get_secret();
        let deleted = entry.delete_credential();
        match (read, deleted) {
            (Ok(read), Ok(())) if read == value => Ok(()),
            (Ok(_), Ok(())) => Err(StorageError::InvalidData),
            (Err(error), _) | (_, Err(error)) => Err(map_keyring_error(&error)),
        }
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, ()>, StorageError> {
        self.lock.lock().map_err(|_| StorageError::Unavailable)
    }

    fn entry(&self, service: &str, user: &str) -> Result<Entry, StorageError> {
        if self.modifiers.is_empty() {
            Entry::new_in_store(&self.store, service, user)
                .map_err(|error| map_keyring_error(&error))
        } else {
            let modifiers: HashMap<&str, &str> = self
                .modifiers
                .iter()
                .map(|(name, value)| (name.as_str(), value.as_str()))
                .collect();
            Entry::new_in_store_with_modifiers(&self.store, service, user, &modifiers)
                .map_err(|error| map_keyring_error(&error))
        }
    }

    fn account_entry(&self, account: &AccountRef) -> Result<Entry, StorageError> {
        self.entry(KEYRING_SERVICE, &account_identifier(account))
    }

    fn read_map(&self, account: &AccountRef) -> Result<Option<SecretMap>, StorageError> {
        let entry = self.account_entry(account)?;
        match entry.get_secret() {
            Ok(bytes) => {
                let encoded: BTreeMap<String, String> =
                    serde_json::from_slice(&bytes).map_err(|_| StorageError::InvalidData)?;
                encoded
                    .into_iter()
                    .map(|(key, value)| {
                        BASE64
                            .decode(value)
                            .map(|value| (key, value))
                            .map_err(|_| StorageError::InvalidData)
                    })
                    .collect::<Result<_, _>>()
                    .map(Some)
            }
            Err(keyring_core::Error::NoEntry) => Ok(None),
            Err(error) => Err(map_keyring_error(&error)),
        }
    }

    fn write_map(&self, account: &AccountRef, map: &SecretMap) -> Result<(), StorageError> {
        let entry = self.account_entry(account)?;
        let encoded: BTreeMap<&str, String> = map
            .iter()
            .map(|(key, value)| (key.as_str(), BASE64.encode(value)))
            .collect();
        let bytes = serde_json::to_vec(&encoded).map_err(|_| StorageError::InvalidData)?;
        entry
            .set_secret(&bytes)
            .map_err(|error| map_keyring_error(&error))
    }
}

type SecretMap = BTreeMap<String, Vec<u8>>;

fn account_identifier(account: &AccountRef) -> String {
    format!(
        "{}:{}|{}",
        account.connection_id.0.len(),
        account.connection_id.0,
        account.user_id
    )
}

fn map_keyring_error(error: &keyring_core::Error) -> StorageError {
    match error {
        keyring_core::Error::BadDataFormat(..)
        | keyring_core::Error::BadEncoding(_)
        | keyring_core::Error::BadStoreFormat(_) => StorageError::InvalidData,
        _ => StorageError::Unavailable,
    }
}

impl SecretStore for KeyringSecretStore {
    fn read(&self, account: &AccountRef, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        let _guard = self.lock()?;
        Ok(self
            .read_map(account)?
            .and_then(|map| map.get(key).cloned()))
    }

    fn write(&self, account: &AccountRef, key: &str, value: &[u8]) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let mut map = self.read_map(account)?.unwrap_or_default();
        map.insert(key.to_string(), value.to_vec());
        self.write_map(account, &map)
    }

    fn delete(&self, account: &AccountRef, key: &str) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let Some(mut map) = self.read_map(account)? else {
            return Ok(());
        };
        if map.remove(key).is_none() {
            return Ok(());
        }
        if map.is_empty() {
            let entry = self.account_entry(account)?;
            match entry.delete_credential() {
                Ok(()) | Err(keyring_core::Error::NoEntry) => Ok(()),
                Err(error) => Err(map_keyring_error(&error)),
            }
        } else {
            self.write_map(account, &map)
        }
    }

    fn delete_all(&self, account: &AccountRef) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let entry = self.account_entry(account)?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring_core::Error::NoEntry) => Ok(()),
            Err(error) => Err(map_keyring_error(&error)),
        }
    }
}

struct FallbackSecretStore {
    session: SessionSecretStore,
    initial_platform_store: Option<Arc<CredentialStore>>,
    open_platform_store: Box<dyn Fn() -> Option<Arc<CredentialStore>> + Send + Sync>,
    modifiers: EntryModifiers,
}

impl SecretStore for FallbackSecretStore {
    fn read(&self, account: &AccountRef, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        match self.session.read(account, key)? {
            Some(value) => Ok(Some(value)),
            None => Err(StorageError::Unavailable),
        }
    }

    fn write(&self, account: &AccountRef, key: &str, value: &[u8]) -> Result<(), StorageError> {
        self.session.write(account, key, value)
    }

    fn delete(&self, account: &AccountRef, key: &str) -> Result<(), StorageError> {
        self.session.delete(account, key)
    }

    fn delete_all(&self, account: &AccountRef) -> Result<(), StorageError> {
        let session_result = self.session.delete_all(account);
        let mut platform_cleared = false;
        if let Some(store) = self.initial_platform_store.clone() {
            platform_cleared = KeyringSecretStore::new(store, self.modifiers.clone())
                .delete_all(account)
                .is_ok();
        }
        if !platform_cleared && let Some(store) = (self.open_platform_store)() {
            platform_cleared = KeyringSecretStore::new(store, self.modifiers.clone())
                .delete_all(account)
                .is_ok();
        }
        session_result?;
        if platform_cleared {
            Ok(())
        } else {
            Err(StorageError::Unavailable)
        }
    }
}

#[must_use]
pub fn secret_store_or_session(
    platform_store: Option<Arc<CredentialStore>>,
) -> Arc<dyn SecretStore> {
    secret_store_or_session_with(move || platform_store.clone())
}

#[must_use]
pub fn secret_store_or_session_with<F>(open_platform_store: F) -> Arc<dyn SecretStore>
where
    F: Fn() -> Option<Arc<CredentialStore>> + Send + Sync + 'static,
{
    secret_store_or_session_with_modifiers(open_platform_store, &[])
}

#[must_use]
pub fn secret_store_or_session_with_modifiers<F>(
    open_platform_store: F,
    modifiers: &[(&str, &str)],
) -> Arc<dyn SecretStore>
where
    F: Fn() -> Option<Arc<CredentialStore>> + Send + Sync + 'static,
{
    let initial_platform_store = open_platform_store();
    if let Some(store) = initial_platform_store.clone()
        && let Ok(secrets) = KeyringSecretStore::open_with_modifiers(store, modifiers)
    {
        return Arc::new(secrets);
    }
    Arc::new(FallbackSecretStore {
        session: SessionSecretStore::new(),
        initial_platform_store,
        open_platform_store: Box::new(open_platform_store),
        modifiers: owned_modifiers(modifiers),
    })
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
        let mut version = Self::schema_version(&connection)?;
        if version > METADATA_SCHEMA_VERSION {
            return Err(StorageError::InvalidData);
        }
        if version == 0 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                     CREATE TABLE accounts (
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
                     PRAGMA user_version = 1;
                     COMMIT;",
                )
                .map_err(|error| map_sqlite_error(&error))?;
            version = 1;
        }
        if version == 1 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                     CREATE TABLE active_account (
                        connection_id TEXT NOT NULL,
                        user_id TEXT NOT NULL,
                        PRIMARY KEY (connection_id, user_id)
                     ) STRICT;
                     PRAGMA user_version = 2;
                     COMMIT;",
                )
                .map_err(|error| map_sqlite_error(&error))?;
            version = 2;
        }
        if version == 2 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                     ALTER TABLE accounts ADD COLUMN has_stored_access INTEGER NOT NULL DEFAULT 0;
                     PRAGMA user_version = 3;
                     COMMIT;",
                )
                .map_err(|error| map_sqlite_error(&error))?;
            version = 3;
        }
        if version == 3 {
            connection
                .execute_batch(
                    "BEGIN IMMEDIATE;
                     CREATE TABLE pending_secret_cleanup (
                        connection_id TEXT NOT NULL,
                        user_id TEXT NOT NULL,
                        backend_kind TEXT NOT NULL,
                        PRIMARY KEY (connection_id, user_id)
                     ) STRICT;
                     PRAGMA user_version = 4;
                     COMMIT;",
                )
                .map_err(|error| map_sqlite_error(&error))?;
            version = 4;
        }
        if version != METADATA_SCHEMA_VERSION {
            return Err(StorageError::InvalidData);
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
                        display_address, identity_json, has_stored_access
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
                    row.get::<_, i64>(6)?,
                ))
            })
            .map_err(|error| map_sqlite_error(&error))?;
        let mut accounts = Vec::new();
        for row in rows {
            let (
                connection_id,
                user_id,
                service_id,
                backend_kind,
                display_address,
                identity_json,
                has_stored_access,
            ) = row.map_err(|error| map_sqlite_error(&error))?;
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
                has_stored_access: has_stored_access != 0,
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
                        display_address, identity_json, created_at, has_stored_access
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                    rusqlite::params![
                        account.account.connection_id.0,
                        account.account.user_id,
                        local_id,
                        account.service_id,
                        account.backend_kind,
                        account.display_address,
                        identity_json,
                        now_nanos(),
                        i64::from(account.has_stored_access),
                    ],
                )
                .map_err(|error| map_sqlite_error(&error))?;
        }
        transaction
            .commit()
            .map_err(|error| map_sqlite_error(&error))
    }

    fn load_active_account(&self) -> Result<Option<AccountRef>, StorageError> {
        let _guard = self.lock()?;
        let connection = self.open_metadata()?;
        let mut statement = connection
            .prepare("SELECT connection_id, user_id FROM active_account LIMIT 1")
            .map_err(|error| map_sqlite_error(&error))?;
        let mut rows = statement
            .query([])
            .map_err(|error| map_sqlite_error(&error))?;
        match rows.next().map_err(|error| map_sqlite_error(&error))? {
            Some(row) => Ok(Some(AccountRef {
                connection_id: crate::ConnectionId(
                    row.get(0).map_err(|error| map_sqlite_error(&error))?,
                ),
                user_id: row.get(1).map_err(|error| map_sqlite_error(&error))?,
            })),
            None => Ok(None),
        }
    }

    fn save_active_account(&self, account: Option<&AccountRef>) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let mut connection = self.open_metadata()?;
        let transaction = connection
            .transaction()
            .map_err(|error| map_sqlite_error(&error))?;
        transaction
            .execute("DELETE FROM active_account", [])
            .map_err(|error| map_sqlite_error(&error))?;
        if let Some(account) = account {
            transaction
                .execute(
                    "INSERT INTO active_account (connection_id, user_id) VALUES (?1, ?2)",
                    rusqlite::params![account.connection_id.0, account.user_id],
                )
                .map_err(|error| map_sqlite_error(&error))?;
        }
        transaction
            .commit()
            .map_err(|error| map_sqlite_error(&error))
    }

    fn load_pending_secret_cleanups(&self) -> Result<Vec<PendingSecretCleanup>, StorageError> {
        let _guard = self.lock()?;
        let connection = self.open_metadata()?;
        let mut statement = connection
            .prepare(
                "SELECT connection_id, user_id, backend_kind
                 FROM pending_secret_cleanup
                 ORDER BY connection_id, user_id",
            )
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
        let mut cleanups = Vec::new();
        for row in rows {
            let (connection_id, user_id, backend_kind) =
                row.map_err(|error| map_sqlite_error(&error))?;
            cleanups.push(PendingSecretCleanup {
                account: AccountRef {
                    connection_id: crate::ConnectionId(connection_id),
                    user_id,
                },
                backend_kind,
            });
        }
        Ok(cleanups)
    }

    fn save_pending_secret_cleanup(
        &self,
        cleanup: &PendingSecretCleanup,
    ) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let connection = self.open_metadata()?;
        connection
            .execute(
                "INSERT INTO pending_secret_cleanup (connection_id, user_id, backend_kind)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(connection_id, user_id) DO UPDATE SET backend_kind = excluded.backend_kind",
                rusqlite::params![
                    cleanup.account.connection_id.0,
                    cleanup.account.user_id,
                    cleanup.backend_kind,
                ],
            )
            .map_err(|error| map_sqlite_error(&error))?;
        Ok(())
    }

    fn delete_pending_secret_cleanup(&self, account: &AccountRef) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let connection = self.open_metadata()?;
        connection
            .execute(
                "DELETE FROM pending_secret_cleanup
                 WHERE connection_id = ?1 AND user_id = ?2",
                rusqlite::params![account.connection_id.0, account.user_id],
            )
            .map_err(|error| map_sqlite_error(&error))?;
        Ok(())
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
    active_account: Option<AccountRef>,
    pending_secret_cleanups: Vec<PendingSecretCleanup>,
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

    fn delete_user_data(&self, account: &AccountRef) -> Result<(), StorageError> {
        self.state()?.preferences.remove(account);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

    use keyring_core::api::CredentialStoreApi;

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

    #[test]
    fn sqlite_storage_migrates_metadata_and_preserves_accounts_and_active_selection() {
        let root = temporary_directory();
        fs::create_dir_all(&root).expect("create root");
        let legacy = Connection::open(root.join(METADATA_FILE)).expect("legacy metadata");
        legacy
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
                ) STRICT;",
            )
            .expect("legacy schema");
        for (user_id, local_id, created_at) in [("maya", "local-maya", 1), ("sam", "local-sam", 2)]
        {
            let saved = saved_account(user_id);
            let identity_json = serde_json::to_string(&saved.identity).expect("identity json");
            legacy
                .execute(
                    "INSERT INTO accounts (
                        connection_id, user_id, local_id, service_id, backend_kind,
                        display_address, identity_json, created_at
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    rusqlite::params![
                        saved.account.connection_id.0,
                        saved.account.user_id,
                        local_id,
                        saved.service_id,
                        saved.backend_kind,
                        saved.display_address,
                        identity_json,
                        created_at,
                    ],
                )
                .expect("legacy account");
        }
        legacy
            .execute_batch("PRAGMA user_version = 1;")
            .expect("legacy version");
        drop(legacy);

        let storage = SqliteAppStorage::new(root.clone());
        assert_eq!(
            storage.load_accounts().expect("migrated accounts"),
            vec![saved_account("maya"), saved_account("sam")]
        );
        assert_eq!(
            storage
                .load_active_account()
                .expect("initial active account"),
            None
        );
        let maya = account("maya");
        let mut stored_maya = saved_account("maya");
        stored_maya.has_stored_access = true;
        storage
            .save_accounts(&[stored_maya.clone(), saved_account("sam")])
            .expect("save stored access");
        storage
            .save_active_account(Some(&maya))
            .expect("save active account");

        let reopened = SqliteAppStorage::new(root.clone());
        assert_eq!(
            reopened.load_accounts().expect("reopened accounts"),
            vec![stored_maya, saved_account("sam")]
        );
        assert_eq!(
            reopened
                .load_active_account()
                .expect("persisted active account"),
            Some(maya)
        );

        reopened
            .save_active_account(None)
            .expect("clear active account");
        let cleared = SqliteAppStorage::new(root.clone());
        assert_eq!(
            cleared
                .load_active_account()
                .expect("cleared active account"),
            None
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn sqlite_storage_migrates_v2_metadata_preserving_accounts_and_active_account() {
        let root = temporary_directory();
        fs::create_dir_all(&root).expect("create root");
        let legacy = Connection::open(root.join(METADATA_FILE)).expect("legacy metadata");
        legacy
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
                CREATE TABLE active_account (
                    connection_id TEXT NOT NULL,
                    user_id TEXT NOT NULL,
                    PRIMARY KEY (connection_id, user_id)
                ) STRICT;",
            )
            .expect("legacy schema");
        for (user_id, local_id, created_at) in [("maya", "local-maya", 1), ("sam", "local-sam", 2)]
        {
            let saved = saved_account(user_id);
            let identity_json = serde_json::to_string(&saved.identity).expect("identity json");
            legacy
                .execute(
                    "INSERT INTO accounts (
                        connection_id, user_id, local_id, service_id, backend_kind,
                        display_address, identity_json, created_at
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    rusqlite::params![
                        saved.account.connection_id.0,
                        saved.account.user_id,
                        local_id,
                        saved.service_id,
                        saved.backend_kind,
                        saved.display_address,
                        identity_json,
                        created_at,
                    ],
                )
                .expect("legacy account");
        }
        let maya = account("maya");
        legacy
            .execute(
                "INSERT INTO active_account (connection_id, user_id) VALUES (?1, ?2)",
                rusqlite::params![maya.connection_id.0, maya.user_id],
            )
            .expect("legacy active account");
        legacy
            .execute_batch("PRAGMA user_version = 2;")
            .expect("legacy version");
        drop(legacy);

        let storage = SqliteAppStorage::new(root.clone());
        assert_eq!(
            storage.load_accounts().expect("migrated accounts"),
            vec![saved_account("maya"), saved_account("sam")]
        );
        assert_eq!(
            storage
                .load_active_account()
                .expect("preserved active account"),
            Some(maya)
        );
        let _ = fs::remove_dir_all(root);
    }

    fn mock_keyring_store() -> (Arc<keyring_core::mock::Store>, Arc<CredentialStore>) {
        let raw = keyring_core::mock::Store::new().expect("mock keyring store");
        let typed: Arc<CredentialStore> = raw.clone();
        (raw, typed)
    }

    struct RecordingModifierStore {
        inner: Arc<keyring_core::mock::Store>,
        expected_modifiers: Vec<(String, String)>,
        builds: AtomicU64,
    }

    impl CredentialStoreApi for RecordingModifierStore {
        fn vendor(&self) -> String {
            "recording".to_string()
        }

        fn id(&self) -> String {
            "recording".to_string()
        }

        fn build(
            &self,
            service: &str,
            user: &str,
            modifiers: Option<&HashMap<&str, &str>>,
        ) -> keyring_core::Result<Entry> {
            let matches = modifiers.is_some_and(|modifiers| {
                modifiers.len() == self.expected_modifiers.len()
                    && self.expected_modifiers.iter().all(|(name, value)| {
                        modifiers
                            .get(name.as_str())
                            .is_some_and(|actual| *actual == value.as_str())
                    })
            });
            if !matches {
                return Err(keyring_core::Error::Invalid(
                    "modifiers".to_string(),
                    "expected configured entry modifiers".to_string(),
                ));
            }
            self.builds.fetch_add(1, Ordering::SeqCst);
            self.inner.build(service, user, None)
        }

        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
    }

    fn fail_probe_entry(store: &Arc<CredentialStore>) {
        let entry = Entry::new_in_store(store, KEYRING_PROBE_SERVICE, KEYRING_PROBE_USER)
            .expect("probe entry");
        let cred = entry
            .as_any()
            .downcast_ref::<keyring_core::mock::Cred>()
            .expect("mock credential");
        cred.set_error(keyring_core::Error::NoStorageAccess(Box::new(
            std::io::Error::other("store unavailable"),
        )));
    }

    #[test]
    fn keyring_secret_store_scopes_and_deletes_account_secrets() {
        let raw = keyring_core::mock::Store::new().expect("mock keyring store");
        let typed: Arc<CredentialStore> = raw;
        let store = KeyringSecretStore::open(typed).expect("open keyring secrets");
        let maya = account("maya");
        let sam = account("sam");

        store
            .write(&maya, "credentials", b"maya-credentials")
            .expect("write maya credentials");
        store
            .write(&maya, "session", b"maya-session")
            .expect("write maya session");
        store
            .write(&sam, "credentials", b"sam-credentials")
            .expect("write sam credentials");

        assert_eq!(
            store.read(&maya, "credentials").expect("maya credentials"),
            Some(b"maya-credentials".to_vec())
        );
        assert_eq!(
            store.read(&maya, "session").expect("maya session"),
            Some(b"maya-session".to_vec())
        );
        assert_eq!(
            store.read(&sam, "credentials").expect("sam credentials"),
            Some(b"sam-credentials".to_vec())
        );
        assert_eq!(store.read(&maya, "missing").expect("missing"), None);
        store.delete(&maya, "missing").expect("delete missing");

        store
            .delete(&maya, "credentials")
            .expect("delete maya credentials");
        assert_eq!(
            store
                .read(&maya, "credentials")
                .expect("deleted credentials"),
            None
        );
        assert_eq!(
            store.read(&maya, "session").expect("kept session"),
            Some(b"maya-session".to_vec())
        );

        store.delete_all(&maya).expect("delete all maya");
        assert_eq!(store.read(&maya, "session").expect("deleted session"), None);
        assert_eq!(
            store.read(&sam, "credentials").expect("sam kept"),
            Some(b"sam-credentials".to_vec())
        );
    }

    #[test]
    fn keyring_secret_store_maps_unavailable_store_errors() {
        let (_raw, typed) = mock_keyring_store();
        let store = KeyringSecretStore::open(typed.clone()).expect("open keyring secrets");
        let maya = account("maya");
        let entry = Entry::new_in_store(&typed, KEYRING_SERVICE, &account_identifier(&maya))
            .expect("account entry");
        let cred = entry
            .as_any()
            .downcast_ref::<keyring_core::mock::Cred>()
            .expect("mock credential");
        cred.set_error(keyring_core::Error::NoStorageAccess(Box::new(
            std::io::Error::other("locked"),
        )));

        assert_eq!(
            store
                .write(&maya, "credentials", b"value")
                .expect_err("unavailable write"),
            StorageError::Unavailable
        );
        cred.set_error(keyring_core::Error::NoStorageAccess(Box::new(
            std::io::Error::other("locked"),
        )));
        assert_eq!(
            store.delete_all(&maya).expect_err("unavailable delete"),
            StorageError::Unavailable
        );
    }

    #[test]
    fn unavailable_platform_store_falls_back_to_session_only() {
        let (_raw, typed) = mock_keyring_store();
        fail_probe_entry(&typed);
        let Err(error) = KeyringSecretStore::open(typed.clone()) else {
            panic!("probe should fail");
        };
        assert_eq!(error, StorageError::Unavailable);

        fail_probe_entry(&typed);
        let secrets = secret_store_or_session(Some(typed.clone()));
        let maya = account("maya");
        secrets
            .write(&maya, "credentials", b"session-only")
            .expect("session fallback write");
        assert_eq!(
            secrets
                .read(&maya, "credentials")
                .expect("session fallback read"),
            Some(b"session-only".to_vec())
        );

        fail_probe_entry(&typed);
        let reopened = secret_store_or_session(Some(typed));
        assert_eq!(
            reopened
                .read(&maya, "credentials")
                .expect_err("reopened read"),
            StorageError::Unavailable
        );
    }

    #[test]
    fn fallback_store_serves_current_session_secrets_without_platform_store() {
        let fallback = secret_store_or_session_with(|| None);
        let maya = account("maya");
        fallback
            .write(&maya, "credentials", b"session-secret")
            .expect("session write");
        assert_eq!(
            fallback.read(&maya, "credentials").expect("session read"),
            Some(b"session-secret".to_vec())
        );
        assert_eq!(
            fallback
                .delete_all(&maya)
                .expect_err("platform cleanup unavailable"),
            StorageError::Unavailable
        );
        assert_eq!(
            fallback
                .read(&maya, "credentials")
                .expect_err("session cleared"),
            StorageError::Unavailable
        );
    }

    #[test]
    fn keyring_secret_store_reports_corrupt_secret_data() {
        let (_raw, typed) = mock_keyring_store();
        let store = KeyringSecretStore::open(typed.clone()).expect("open keyring secrets");
        let maya = account("maya");
        let entry = Entry::new_in_store(&typed, KEYRING_SERVICE, &account_identifier(&maya))
            .expect("account entry");
        entry
            .set_secret(b"not valid secret map")
            .expect("write corrupt secret");
        assert_eq!(
            store
                .read(&maya, "credentials")
                .expect_err("corrupt secret data"),
            StorageError::InvalidData
        );
    }

    #[test]
    fn fallback_store_clears_earlier_platform_secrets_on_delete_all() {
        let (_raw, typed) = mock_keyring_store();
        let platform = KeyringSecretStore::open(typed.clone()).expect("open platform store");
        let maya = account("maya");
        let sam = account("sam");
        platform
            .write(&maya, "credentials", b"maya-credentials")
            .expect("maya credentials");
        platform
            .write(&maya, "session", b"maya-session")
            .expect("maya session");
        platform
            .write(&sam, "credentials", b"sam-credentials")
            .expect("sam credentials");

        fail_probe_entry(&typed);
        let fallback = secret_store_or_session(Some(typed));
        fallback
            .write(&maya, "credentials", b"session-only")
            .expect("session fallback");
        fallback.delete_all(&maya).expect("fallback delete all");

        assert_eq!(
            fallback
                .read(&maya, "credentials")
                .expect_err("fallback credentials"),
            StorageError::Unavailable
        );
        assert_eq!(
            platform
                .read(&maya, "credentials")
                .expect("platform credentials"),
            None
        );
        assert_eq!(
            platform.read(&maya, "session").expect("platform session"),
            None
        );
        assert_eq!(
            platform.read(&sam, "credentials").expect("sam credentials"),
            Some(b"sam-credentials".to_vec())
        );
    }

    #[test]
    fn keyring_secret_store_applies_configured_modifiers_to_all_entry_operations() {
        let inner = keyring_core::mock::Store::new().expect("mock keyring store");
        let recording = Arc::new(RecordingModifierStore {
            inner,
            expected_modifiers: vec![(
                "access-policy".to_string(),
                "when-unlocked-this-device-only".to_string(),
            )],
            builds: AtomicU64::new(0),
        });
        let store: Arc<CredentialStore> = recording.clone();
        let modifiers = [("access-policy", "when-unlocked-this-device-only")];
        let secrets = KeyringSecretStore::open_with_modifiers(store, &modifiers)
            .expect("open with modifiers");
        let maya = account("maya");

        secrets
            .write(&maya, "credentials", b"value")
            .expect("write credentials");
        assert_eq!(
            secrets
                .read(&maya, "credentials")
                .expect("read credentials"),
            Some(b"value".to_vec())
        );
        secrets
            .delete(&maya, "credentials")
            .expect("delete credentials");
        assert_eq!(
            secrets
                .read(&maya, "credentials")
                .expect("deleted credentials"),
            None
        );
        secrets
            .write(&maya, "session", b"session")
            .expect("write session");
        secrets.delete_all(&maya).expect("delete all");
        assert_eq!(
            secrets.read(&maya, "session").expect("deleted session"),
            None
        );
        assert!(recording.builds.load(Ordering::SeqCst) > 0);
    }

    #[test]
    fn fallback_store_uses_configured_modifiers_for_platform_cleanup() {
        let inner = keyring_core::mock::Store::new().expect("mock keyring store");
        let recording = Arc::new(RecordingModifierStore {
            inner,
            expected_modifiers: vec![(
                "access-policy".to_string(),
                "when-unlocked-this-device-only".to_string(),
            )],
            builds: AtomicU64::new(0),
        });
        let store: Arc<CredentialStore> = recording;
        let modifiers = [("access-policy", "when-unlocked-this-device-only")];
        let platform =
            KeyringSecretStore::open_with_modifiers(store.clone(), &modifiers).expect("open");
        let maya = account("maya");
        platform
            .write(&maya, "credentials", b"credentials")
            .expect("write credentials");
        platform
            .write(&maya, "session", b"session")
            .expect("write session");

        let available = Arc::new(AtomicBool::new(false));
        let gate = Arc::clone(&available);
        let cleanup_store = store;
        let fallback = secret_store_or_session_with_modifiers(
            move || {
                if gate.load(Ordering::SeqCst) {
                    Some(cleanup_store.clone())
                } else {
                    None
                }
            },
            &modifiers,
        );
        fallback
            .write(&maya, "credentials", b"session-only")
            .expect("session fallback");
        available.store(true, Ordering::SeqCst);
        fallback.delete_all(&maya).expect("fallback cleanup");

        assert_eq!(
            platform
                .read(&maya, "credentials")
                .expect("platform credentials"),
            None
        );
        assert_eq!(
            platform.read(&maya, "session").expect("platform session"),
            None
        );
    }

    #[test]
    fn fallback_store_retries_platform_store_for_cleanup() {
        let (_raw, typed) = mock_keyring_store();
        let platform = KeyringSecretStore::open(typed.clone()).expect("open platform store");
        let maya = account("maya");
        platform
            .write(&maya, "credentials", b"maya-credentials")
            .expect("maya credentials");
        platform
            .write(&maya, "session", b"maya-session")
            .expect("maya session");

        let available = Arc::new(AtomicBool::new(false));
        let cleanup_store = typed;
        let gate = Arc::clone(&available);
        let fallback = secret_store_or_session_with(move || {
            if gate.load(Ordering::SeqCst) {
                Some(cleanup_store.clone())
            } else {
                None
            }
        });
        fallback
            .write(&maya, "credentials", b"session-only")
            .expect("session fallback");
        available.store(true, Ordering::SeqCst);
        fallback.delete_all(&maya).expect("fallback cleanup");

        assert_eq!(
            fallback
                .read(&maya, "credentials")
                .expect_err("fallback credentials"),
            StorageError::Unavailable
        );
        assert_eq!(
            platform
                .read(&maya, "credentials")
                .expect("platform credentials"),
            None
        );
        assert_eq!(
            platform.read(&maya, "session").expect("platform session"),
            None
        );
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

    #[test]
    fn sqlite_storage_migrates_v3_metadata_preserving_accounts_and_active_account() {
        let root = temporary_directory();
        fs::create_dir_all(&root).expect("create root");
        let legacy = Connection::open(root.join(METADATA_FILE)).expect("legacy metadata");
        legacy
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
                    has_stored_access INTEGER NOT NULL DEFAULT 0,
                    PRIMARY KEY (connection_id, user_id)
                ) STRICT;
                CREATE TABLE active_account (
                    connection_id TEXT NOT NULL,
                    user_id TEXT NOT NULL,
                    PRIMARY KEY (connection_id, user_id)
                ) STRICT;",
            )
            .expect("legacy schema");
        let mut saved = saved_account("maya");
        saved.has_stored_access = true;
        let identity_json = serde_json::to_string(&saved.identity).expect("identity json");
        legacy
            .execute(
                "INSERT INTO accounts (
                    connection_id, user_id, local_id, service_id, backend_kind,
                    display_address, identity_json, created_at, has_stored_access
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                rusqlite::params![
                    saved.account.connection_id.0,
                    saved.account.user_id,
                    "local-maya",
                    saved.service_id,
                    saved.backend_kind,
                    saved.display_address,
                    identity_json,
                    1,
                    1,
                ],
            )
            .expect("legacy account");
        legacy
            .execute(
                "INSERT INTO active_account (connection_id, user_id) VALUES (?1, ?2)",
                rusqlite::params![saved.account.connection_id.0, saved.account.user_id],
            )
            .expect("legacy active account");
        legacy
            .execute_batch("PRAGMA user_version = 3;")
            .expect("legacy version");
        drop(legacy);

        let storage = SqliteAppStorage::new(root.clone());
        assert_eq!(
            storage.load_accounts().expect("migrated accounts"),
            vec![saved.clone()]
        );
        assert_eq!(
            storage
                .load_active_account()
                .expect("preserved active account"),
            Some(saved.account.clone())
        );
        assert_eq!(
            storage
                .load_pending_secret_cleanups()
                .expect("pending cleanups")
                .len(),
            0
        );
        let _ = fs::remove_dir_all(root);
    }
}
