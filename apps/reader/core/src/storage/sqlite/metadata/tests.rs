use std::fs;

use rusqlite::Connection;

use super::*;
use crate::storage::migrations::metadata_runner;
use crate::storage::sqlite::SqliteAppStorage;
use crate::storage::test_support::{account, saved_account, temporary_directory};
use crate::storage::{AppStorage, StorageError};

fn assert_metadata_current(root: &Path) {
    let connection = Connection::open(root.join(METADATA_FILE)).expect("metadata");
    let mut statement = connection
        .prepare("SELECT version FROM refinery_schema_history ORDER BY version")
        .expect("history statement");
    let versions: Vec<i32> = statement
        .query_map([], |row| row.get(0))
        .expect("history rows")
        .collect::<Result<_, _>>()
        .expect("history versions");
    let expected: Vec<i32> = metadata_runner()
        .get_migrations()
        .iter()
        .map(refinery::Migration::version)
        .collect();
    assert_eq!(versions, expected);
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
    for (user_id, local_id, created_at) in [("maya", "local-maya", 1), ("sam", "local-sam", 2)] {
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
    assert!(root.join("metadata.db.pre-v4.bak").exists());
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
    for (user_id, local_id, created_at) in [("maya", "local-maya", 1), ("sam", "local-sam", 2)] {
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

    let snapshot_path = root.join("metadata.db.pre-v4.bak");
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
            "UPDATE refinery_schema_history SET checksum = 'tampered' WHERE version = 2",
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

#[test]
fn sqlite_storage_upgrades_current_branch_custom_history_metadata() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let saved = create_legacy_v4_metadata(&root);
    let legacy = Connection::open(root.join(METADATA_FILE)).expect("legacy metadata");
    legacy
        .execute_batch(
            "CREATE TABLE schema_migration (
                version INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                checksum TEXT NOT NULL
            ) STRICT;
            INSERT INTO schema_migration (version, name, checksum)
            VALUES (1, 'accounts', 'legacy');
            PRAGMA user_version = 5;",
        )
        .expect("legacy custom history");
    drop(legacy);

    let storage = SqliteAppStorage::new(root.clone());
    assert_eq!(
        storage.load_accounts().expect("migrated accounts"),
        vec![saved]
    );
    assert_metadata_current(&root);
    assert!(root.join("metadata.db.pre-v4.bak").exists());
    let migrated = Connection::open(root.join(METADATA_FILE)).expect("metadata");
    let custom_history_table: i64 = migrated
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master
             WHERE type = 'table' AND name = 'schema_migration'",
            [],
            |row| row.get(0),
        )
        .expect("custom history table");
    assert_eq!(custom_history_table, 0);
    let _ = fs::remove_dir_all(root);
}
