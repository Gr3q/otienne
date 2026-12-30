use std::collections::BTreeMap;
use std::fs;

use super::*;
use crate::storage::migrations::account_runner;
use crate::storage::sqlite::{METADATA_FILE, SqliteAppStorage};
use crate::storage::test_support::{account, saved_account, temporary_directory};
use crate::storage::{AppStorage, UserPreferences};

#[test]
fn sqlite_storage_migrates_legacy_account_database_with_history_and_snapshot() {
    let root = temporary_directory();
    let storage = SqliteAppStorage::new(root.clone());
    storage
        .save_accounts(&[saved_account("maya")])
        .expect("save account");
    let metadata = Connection::open(root.join(METADATA_FILE)).expect("metadata");
    let local_id: String = metadata
        .query_row(
            "SELECT local_id FROM accounts WHERE user_id = 'maya'",
            [],
            |row| row.get(0),
        )
        .expect("local id");
    drop(metadata);

    let account_path = database_path(&root, &local_id);
    fs::create_dir_all(account_path.parent().expect("accounts directory"))
        .expect("create accounts");
    let legacy = Connection::open(&account_path).expect("legacy account");
    legacy
        .execute_batch(
            "CREATE TABLE preferences (
                key TEXT PRIMARY KEY,
                value_json TEXT NOT NULL
            ) STRICT;
            INSERT INTO preferences (key, value_json) VALUES ('show_read.feed', 'true');
            PRAGMA user_version = 1;",
        )
        .expect("legacy account schema");
    drop(legacy);

    let preferences = storage
        .load_preferences(&account("maya"))
        .expect("migrated preferences");
    assert_eq!(
        preferences,
        UserPreferences {
            values: BTreeMap::from([("show_read.feed".to_string(), serde_json::json!(true))])
        }
    );

    let migrated = Connection::open(&account_path).expect("migrated account");
    let history_count: i64 = migrated
        .query_row("SELECT COUNT(*) FROM refinery_schema_history", [], |row| {
            row.get(0)
        })
        .expect("account history");
    assert_eq!(
        usize::try_from(history_count).expect("history count"),
        account_runner().get_migrations().len()
    );
    drop(migrated);

    let snapshot_path = root
        .join("accounts")
        .join(format!("{local_id}.db.pre-v1.bak"));
    assert!(snapshot_path.exists());
    let snapshot = Connection::open(&snapshot_path).expect("account snapshot");
    let snapshot_version: i64 = snapshot
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("snapshot version");
    assert_eq!(snapshot_version, 1);
    drop(snapshot);

    let extra_snapshot = root
        .join("accounts")
        .join(format!("{local_id}.db.pre-v1.1.bak"));
    fs::write(&extra_snapshot, b"extra snapshot").expect("extra snapshot");
    storage
        .delete_user_data(&account("maya"))
        .expect("delete user data");
    assert!(!account_path.exists());
    assert!(!snapshot_path.exists());
    assert!(!extra_snapshot.exists());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn sqlite_storage_upgrades_legacy_custom_history_account_database() {
    let root = temporary_directory();
    let storage = SqliteAppStorage::new(root.clone());
    storage
        .save_accounts(&[saved_account("maya")])
        .expect("save account");
    let metadata = Connection::open(root.join(METADATA_FILE)).expect("metadata");
    let local_id: String = metadata
        .query_row(
            "SELECT local_id FROM accounts WHERE user_id = 'maya'",
            [],
            |row| row.get(0),
        )
        .expect("local id");
    drop(metadata);

    let account_path = database_path(&root, &local_id);
    fs::create_dir_all(account_path.parent().expect("accounts directory"))
        .expect("create accounts");
    let legacy = Connection::open(&account_path).expect("legacy account");
    legacy
        .execute_batch(
            "CREATE TABLE preferences (
                key TEXT PRIMARY KEY,
                value_json TEXT NOT NULL
            ) STRICT;
            CREATE TABLE schema_migration (
                version INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                checksum TEXT NOT NULL
            ) STRICT;
            INSERT INTO preferences (key, value_json) VALUES ('show_read.feed', 'true');
            INSERT INTO schema_migration (version, name, checksum)
            VALUES (1, 'preferences', 'legacy');
            PRAGMA user_version = 2;",
        )
        .expect("legacy account schema");
    drop(legacy);

    assert_eq!(
        storage
            .load_preferences(&account("maya"))
            .expect("upgraded preferences"),
        UserPreferences {
            values: BTreeMap::from([("show_read.feed".to_string(), serde_json::json!(true))])
        }
    );
    let migrated = Connection::open(&account_path).expect("migrated account");
    let history_count: i64 = migrated
        .query_row("SELECT COUNT(*) FROM refinery_schema_history", [], |row| {
            row.get(0)
        })
        .expect("account history");
    assert_eq!(
        usize::try_from(history_count).expect("history count"),
        account_runner().get_migrations().len()
    );
    let old_history_table: i64 = migrated
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master
             WHERE type = 'table' AND name = 'schema_migration'",
            [],
            |row| row.get(0),
        )
        .expect("old history table");
    assert_eq!(old_history_table, 0);
    let snapshot_path = root
        .join("accounts")
        .join(format!("{local_id}.db.pre-v1.bak"));
    let snapshot = Connection::open(&snapshot_path).expect("account snapshot");
    let snapshot_version: i64 = snapshot
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("snapshot version");
    assert_eq!(snapshot_version, 2);
    let snapshot_old_history: i64 = snapshot
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master
             WHERE type = 'table' AND name = 'schema_migration'",
            [],
            |row| row.get(0),
        )
        .expect("snapshot old history");
    assert_eq!(snapshot_old_history, 1);
    drop(snapshot);
    drop(migrated);
    storage
        .delete_user_data(&account("maya"))
        .expect("delete user data");
    assert!(!snapshot_path.exists());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn sqlite_storage_fresh_account_database_has_no_snapshot() {
    let root = temporary_directory();
    let storage = SqliteAppStorage::new(root.clone());
    storage
        .save_accounts(&[saved_account("maya")])
        .expect("save account");
    storage
        .set_preference(&account("maya"), "show_read.feed", &serde_json::json!(true))
        .expect("set preference");
    let has_snapshot = fs::read_dir(root.join("accounts"))
        .expect("accounts directory")
        .flatten()
        .any(|entry| entry.file_name().to_string_lossy().contains(".pre-v"));
    assert!(!has_snapshot);
    let _ = fs::remove_dir_all(root);
}
