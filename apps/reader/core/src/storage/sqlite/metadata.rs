use std::collections::HashMap;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, params};
use uuid::Uuid;

use crate::storage::migrations::{METADATA_MIGRATIONS, migrate};
use crate::storage::sqlite::{METADATA_FILE, map_sqlite_error, open_connection};
use crate::storage::{PendingSecretCleanup, StorageError};
use crate::{AccountRef, SavedAccount};

pub(super) fn open(root: &Path) -> Result<Connection, StorageError> {
    let path = root.join(METADATA_FILE);
    let mut connection = open_connection(&path)?;
    migrate(&mut connection, &path, &METADATA_MIGRATIONS)?;
    Ok(connection)
}

struct AccountRow {
    connection_id: String,
    user_id: String,
    service_id: String,
    backend_kind: String,
    display_address: String,
    identity_json: String,
    has_stored_access: i64,
}

impl AccountRow {
    fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            connection_id: row.get(0)?,
            user_id: row.get(1)?,
            service_id: row.get(2)?,
            backend_kind: row.get(3)?,
            display_address: row.get(4)?,
            identity_json: row.get(5)?,
            has_stored_access: row.get(6)?,
        })
    }

    fn into_saved_account(self) -> Result<SavedAccount, StorageError> {
        let identity =
            serde_json::from_str(&self.identity_json).map_err(|_| StorageError::InvalidData)?;
        Ok(SavedAccount {
            account: AccountRef {
                connection_id: crate::ConnectionId(self.connection_id),
                user_id: self.user_id,
            },
            service_id: self.service_id,
            backend_kind: self.backend_kind,
            display_address: self.display_address,
            identity,
            has_stored_access: self.has_stored_access != 0,
        })
    }
}

pub(super) fn load_accounts(connection: &Connection) -> Result<Vec<SavedAccount>, StorageError> {
    let mut statement = connection
        .prepare(
            "SELECT connection_id, user_id, service_id, backend_kind,
                    display_address, identity_json, has_stored_access
             FROM accounts
             ORDER BY created_at, local_id",
        )
        .map_err(|error| map_sqlite_error(&error))?;
    let rows = statement
        .query_map([], AccountRow::from_row)
        .map_err(|error| map_sqlite_error(&error))?;
    let mut accounts = Vec::new();
    for row in rows {
        accounts.push(
            row.map_err(|error| map_sqlite_error(&error))?
                .into_saved_account()?,
        );
    }
    Ok(accounts)
}

pub(super) fn save_accounts(
    connection: &mut Connection,
    accounts: &[SavedAccount],
) -> Result<(), StorageError> {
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
                params![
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

pub(super) fn load_active_account(
    connection: &Connection,
) -> Result<Option<AccountRef>, StorageError> {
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

pub(super) fn save_active_account(
    connection: &mut Connection,
    account: Option<&AccountRef>,
) -> Result<(), StorageError> {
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
                params![account.connection_id.0, account.user_id],
            )
            .map_err(|error| map_sqlite_error(&error))?;
    }
    transaction
        .commit()
        .map_err(|error| map_sqlite_error(&error))
}

pub(super) fn load_pending_secret_cleanups(
    connection: &Connection,
) -> Result<Vec<PendingSecretCleanup>, StorageError> {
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

pub(super) fn save_pending_secret_cleanup(
    connection: &Connection,
    cleanup: &PendingSecretCleanup,
) -> Result<(), StorageError> {
    connection
        .execute(
            "INSERT INTO pending_secret_cleanup (connection_id, user_id, backend_kind)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(connection_id, user_id) DO UPDATE SET backend_kind = excluded.backend_kind",
            params![
                cleanup.account.connection_id.0,
                cleanup.account.user_id,
                cleanup.backend_kind,
            ],
        )
        .map_err(|error| map_sqlite_error(&error))?;
    Ok(())
}

pub(super) fn delete_pending_secret_cleanup(
    connection: &Connection,
    account: &AccountRef,
) -> Result<(), StorageError> {
    connection
        .execute(
            "DELETE FROM pending_secret_cleanup
             WHERE connection_id = ?1 AND user_id = ?2",
            params![account.connection_id.0, account.user_id],
        )
        .map_err(|error| map_sqlite_error(&error))?;
    Ok(())
}

pub(super) fn find_local_id(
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

pub(super) fn require_local_id(
    connection: &Connection,
    account: &AccountRef,
) -> Result<String, StorageError> {
    find_local_id(connection, account)?.ok_or(StorageError::InvalidData)
}

fn now_nanos() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| {
            i64::try_from(duration.as_nanos()).unwrap_or(i64::MAX)
        })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use rusqlite::Connection;

    use super::*;
    use crate::storage::migrations::METADATA_MIGRATIONS;
    use crate::storage::sqlite::SqliteAppStorage;
    use crate::storage::test_support::{account, saved_account, temporary_directory};
    use crate::storage::{AppStorage, StorageError};

    fn assert_metadata_current(root: &Path) {
        let connection = Connection::open(root.join(METADATA_FILE)).expect("metadata");
        let version: i64 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .expect("user version");
        let latest = METADATA_MIGRATIONS.latest_version();
        assert_eq!(version, latest);
        let mut statement = connection
            .prepare("SELECT version FROM schema_migration ORDER BY version")
            .expect("history statement");
        let versions: Vec<i64> = statement
            .query_map([], |row| row.get(0))
            .expect("history rows")
            .collect::<Result<_, _>>()
            .expect("history versions");
        assert_eq!(versions, (1..=latest).collect::<Vec<_>>());
    }

    fn assert_no_metadata_snapshot(root: &Path) {
        let has_snapshot = fs::read_dir(root)
            .expect("read root")
            .flatten()
            .any(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("metadata.db.pre-v")
            });
        assert!(!has_snapshot);
    }

    #[test]
    fn sqlite_storage_fresh_metadata_applies_all_migrations_without_snapshot() {
        let root = temporary_directory();
        let storage = SqliteAppStorage::new(root.clone());
        assert_eq!(storage.load_accounts().expect("accounts").len(), 0);
        assert_metadata_current(&root);
        assert_no_metadata_snapshot(&root);
        let _ = fs::remove_dir_all(root);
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
                    params![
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
        assert_metadata_current(&root);
        assert!(root.join("metadata.db.pre-v5.bak").exists());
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
                    params![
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
                params![maya.connection_id.0, maya.user_id],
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
        assert_metadata_current(&root);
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
                params![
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
                params![saved.account.connection_id.0, saved.account.user_id],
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
        assert_metadata_current(&root);
        let _ = fs::remove_dir_all(root);
    }

    fn create_legacy_v4_metadata(root: &Path) -> crate::SavedAccount {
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
                ) STRICT;
                CREATE TABLE pending_secret_cleanup (
                    connection_id TEXT NOT NULL,
                    user_id TEXT NOT NULL,
                    backend_kind TEXT NOT NULL,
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
                params![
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
                params![saved.account.connection_id.0, saved.account.user_id],
            )
            .expect("legacy active account");
        legacy
            .execute(
                "INSERT INTO pending_secret_cleanup (connection_id, user_id, backend_kind)
                 VALUES (?1, ?2, ?3)",
                params![
                    saved.account.connection_id.0,
                    saved.account.user_id,
                    "greader",
                ],
            )
            .expect("legacy pending cleanup");
        legacy
            .execute_batch("PRAGMA user_version = 4;")
            .expect("legacy version");
        drop(legacy);
        saved
    }

    #[test]
    fn sqlite_storage_migrates_v4_metadata_with_snapshot_and_history() {
        let root = temporary_directory();
        fs::create_dir_all(&root).expect("create root");
        let saved = create_legacy_v4_metadata(&root);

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
                .expect("preserved pending cleanup"),
            vec![PendingSecretCleanup {
                account: saved.account.clone(),
                backend_kind: "greader".to_string(),
            }]
        );
        assert_metadata_current(&root);

        let snapshot_path = root.join("metadata.db.pre-v5.bak");
        assert!(snapshot_path.exists());
        let snapshot = Connection::open(&snapshot_path).expect("snapshot");
        let snapshot_version: i64 = snapshot
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .expect("snapshot version");
        assert_eq!(snapshot_version, 4);
        let snapshot_cleanups: i64 = snapshot
            .query_row("SELECT COUNT(*) FROM pending_secret_cleanup", [], |row| {
                row.get(0)
            })
            .expect("snapshot cleanups");
        assert_eq!(snapshot_cleanups, 1);
        drop(snapshot);

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn sqlite_storage_rejects_newer_metadata_version() {
        let root = temporary_directory();
        fs::create_dir_all(&root).expect("create root");
        let legacy = Connection::open(root.join(METADATA_FILE)).expect("legacy metadata");
        legacy
            .execute_batch("PRAGMA user_version = 6;")
            .expect("newer version");
        drop(legacy);
        let storage = SqliteAppStorage::new(root.clone());
        assert_eq!(
            storage.load_accounts().expect_err("newer metadata"),
            StorageError::InvalidData
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn sqlite_storage_rejects_tampered_migration_history() {
        let root = temporary_directory();
        let storage = SqliteAppStorage::new(root.clone());
        assert_eq!(storage.load_accounts().expect("fresh accounts").len(), 0);
        let connection = Connection::open(root.join(METADATA_FILE)).expect("metadata");
        connection
            .execute(
                "UPDATE schema_migration SET checksum = 'tampered' WHERE version = 2",
                [],
            )
            .expect("tamper checksum");
        drop(connection);
        assert_eq!(
            storage.load_accounts().expect_err("tampered history"),
            StorageError::InvalidData
        );
        let _ = fs::remove_dir_all(root);
    }
}
