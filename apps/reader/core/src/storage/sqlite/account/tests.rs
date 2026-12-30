use std::collections::BTreeMap;
use std::fs;

use super::*;
use crate::storage::migrations::ACCOUNT_MIGRATIONS;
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
    let version: i64 = migrated
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("account version");
    assert_eq!(version, ACCOUNT_MIGRATIONS.latest_version());
    let history_count: i64 = migrated
        .query_row("SELECT COUNT(*) FROM schema_migration", [], |row| {
            row.get(0)
        })
        .expect("account history");
    assert_eq!(history_count, ACCOUNT_MIGRATIONS.latest_version());
    drop(migrated);

    let snapshot_path = root
        .join("accounts")
        .join(format!("{local_id}.db.pre-v2.bak"));
    assert!(snapshot_path.exists());
    let snapshot = Connection::open(&snapshot_path).expect("account snapshot");
    let snapshot_version: i64 = snapshot
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("snapshot version");
    assert_eq!(snapshot_version, 1);
    drop(snapshot);

    storage
        .delete_user_data(&account("maya"))
        .expect("delete user data");
    assert!(!account_path.exists());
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
