use std::fs;

use rusqlite::Connection;

use super::*;
use crate::storage::migrations::{HISTORY_TABLE, metadata_runner};
use crate::storage::sqlite::SqliteAppStorage;
use crate::storage::test_support::{account, saved_account, temporary_directory};
use crate::storage::{AppStorage, PendingSecretCleanup, StorageError};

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

fn table_exists(connection: &Connection, table: &str) -> bool {
    let count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            params![table],
            |row| row.get(0),
        )
        .expect("table count");
    count > 0
}

#[test]
fn sqlite_storage_fresh_metadata_creates_final_v1_schema_without_snapshot() {
    let root = temporary_directory();
    let storage = SqliteAppStorage::new(root.clone());
    assert_eq!(storage.load_accounts().expect("accounts").len(), 0);
    assert_metadata_current(&root);
    assert_no_metadata_snapshot(&root);
    let connection = Connection::open(root.join(METADATA_FILE)).expect("metadata");
    assert!(table_exists(&connection, "accounts"));
    assert!(table_exists(&connection, "active_account"));
    assert!(table_exists(&connection, "pending_secret_cleanup"));
    let has_stored_access: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('accounts')
             WHERE name = 'has_stored_access'",
            [],
            |row| row.get(0),
        )
        .expect("accounts columns");
    assert_eq!(has_stored_access, 1);
    drop(connection);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn sqlite_storage_refuses_pre_refinery_metadata_without_deleting_data() {
    for version in [1_i64, 5_i64] {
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
                    created_at INTEGER NOT NULL
                ) STRICT;",
            )
            .expect("legacy accounts");
        legacy
            .execute(
                "INSERT INTO accounts (
                    connection_id, user_id, local_id, service_id, backend_kind,
                    display_address, identity_json, created_at
                 ) VALUES ('connection', 'maya', 'local', 'freshrss-greader', 'greader',
                           'https://reader.example', '{}', 1)",
                [],
            )
            .expect("legacy account");
        if version == 5 {
            legacy
                .execute_batch(
                    "CREATE TABLE schema_migration (
                        version INTEGER PRIMARY KEY,
                        name TEXT NOT NULL,
                        checksum TEXT NOT NULL
                    ) STRICT;",
                )
                .expect("legacy custom history");
        }
        legacy
            .execute_batch(&format!("PRAGMA user_version = {version};"))
            .expect("legacy version");
        drop(legacy);

        let storage = SqliteAppStorage::new(root.clone());
        assert_eq!(
            storage
                .load_accounts()
                .expect_err("legacy metadata refused"),
            StorageError::InvalidData
        );
        let connection = Connection::open(root.join(METADATA_FILE)).expect("metadata");
        let accounts: i64 = connection
            .query_row("SELECT COUNT(*) FROM accounts", [], |row| row.get(0))
            .expect("preserved accounts");
        assert_eq!(accounts, 1);
        assert!(!table_exists(&connection, HISTORY_TABLE));
        drop(connection);
        let _ = fs::remove_dir_all(root);
    }
}

#[test]
fn sqlite_storage_rejects_tampered_migration_history() {
    let root = temporary_directory();
    let storage = SqliteAppStorage::new(root.clone());
    assert_eq!(storage.load_accounts().expect("fresh accounts").len(), 0);
    let connection = Connection::open(root.join(METADATA_FILE)).expect("metadata");
    connection
        .execute(
            "UPDATE refinery_schema_history SET checksum = 'tampered' WHERE version = 1",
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
fn sqlite_storage_rejects_newer_refinery_history() {
    let root = temporary_directory();
    let storage = SqliteAppStorage::new(root.clone());
    assert_eq!(storage.load_accounts().expect("fresh accounts").len(), 0);
    let connection = Connection::open(root.join(METADATA_FILE)).expect("metadata");
    connection
        .execute(
            "INSERT INTO refinery_schema_history (version, name, applied_on, checksum)
             VALUES (99, 'future', '2026-01-01T00:00:00Z', '1')",
            [],
        )
        .expect("future history");
    drop(connection);
    assert_eq!(
        storage.load_accounts().expect_err("future metadata"),
        StorageError::InvalidData
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn sqlite_storage_scrubs_removed_account_from_metadata_snapshots() {
    let root = temporary_directory();
    let storage = SqliteAppStorage::new(root.clone());
    let maya = account("maya");
    let sam = account("sam");
    storage
        .save_accounts(&[saved_account("maya"), saved_account("sam")])
        .expect("save accounts");
    storage
        .save_active_account(Some(&maya))
        .expect("save active account");
    storage
        .save_pending_secret_cleanup(&PendingSecretCleanup {
            account: maya.clone(),
            backend_kind: "greader".to_string(),
        })
        .expect("save maya cleanup");
    storage
        .save_pending_secret_cleanup(&PendingSecretCleanup {
            account: sam.clone(),
            backend_kind: "greader".to_string(),
        })
        .expect("save sam cleanup");
    let metadata = Connection::open(root.join(METADATA_FILE)).expect("metadata");
    let snapshot_path = root.join("metadata.db.pre-v1.bak");
    metadata
        .execute(
            "VACUUM INTO ?1",
            params![snapshot_path.to_str().expect("snapshot path")],
        )
        .expect("snapshot metadata");
    drop(metadata);

    storage.delete_user_data(&maya).expect("delete maya data");
    let snapshot = Connection::open(&snapshot_path).expect("scrubbed snapshot");
    let maya_accounts: i64 = snapshot
        .query_row(
            "SELECT COUNT(*) FROM accounts WHERE user_id = 'maya'",
            [],
            |row| row.get(0),
        )
        .expect("maya accounts");
    assert_eq!(maya_accounts, 0);
    let sam_accounts: i64 = snapshot
        .query_row(
            "SELECT COUNT(*) FROM accounts WHERE user_id = 'sam'",
            [],
            |row| row.get(0),
        )
        .expect("sam accounts");
    assert_eq!(sam_accounts, 1);
    let active_accounts: i64 = snapshot
        .query_row("SELECT COUNT(*) FROM active_account", [], |row| row.get(0))
        .expect("active accounts");
    assert_eq!(active_accounts, 0);
    let pending_cleanups: Vec<String> = {
        let mut statement = snapshot
            .prepare("SELECT user_id FROM pending_secret_cleanup ORDER BY user_id")
            .expect("cleanup statement");
        statement
            .query_map([], |row| row.get(0))
            .expect("cleanup rows")
            .collect::<Result<_, _>>()
            .expect("cleanup data")
    };
    assert_eq!(pending_cleanups, vec!["sam".to_string()]);
    drop(snapshot);
    let snapshot_bytes = fs::read(&snapshot_path).expect("snapshot bytes");
    assert!(!String::from_utf8_lossy(&snapshot_bytes).contains("maya"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn sqlite_storage_removes_unreadable_metadata_snapshots_on_account_removal() {
    let root = temporary_directory();
    let storage = SqliteAppStorage::new(root.clone());
    storage
        .save_accounts(&[saved_account("maya")])
        .expect("save account");
    let snapshot_path = root.join("metadata.db.pre-v1.bak");
    fs::write(&snapshot_path, b"corrupt snapshot").expect("corrupt snapshot");

    storage
        .delete_user_data(&account("maya"))
        .expect("delete user data");
    assert!(!snapshot_path.exists());
    let _ = fs::remove_dir_all(root);
}
