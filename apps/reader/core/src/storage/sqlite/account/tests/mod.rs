use std::collections::BTreeMap;
use std::fs;

use tempfile::tempdir;

use super::*;
use crate::storage::migrations::{HISTORY_TABLE, account_runner};
use crate::storage::sqlite::{METADATA_FILE, SqliteAppStorage};
use crate::storage::tests::test_support::{account, saved_account};
use crate::storage::{AppStorage, StorageError, UserPreferences};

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

fn local_id_for(root: &Path, user_id: &str) -> String {
    let metadata = Connection::open(root.join(METADATA_FILE)).expect("metadata");
    metadata
        .query_row(
            "SELECT local_id FROM accounts WHERE user_id = ?1",
            params![user_id],
            |row| row.get(0),
        )
        .expect("local id")
}

#[test]
fn sqlite_storage_fresh_account_database_uses_initial_v1_history_without_snapshot() {
    let root = tempdir().expect("temporary directory");
    let storage = SqliteAppStorage::new(root.path().to_path_buf());
    storage
        .save_accounts(&[saved_account("maya")])
        .expect("save account");
    storage
        .set_preference(&account("maya"), "show_read.feed", &serde_json::json!(true))
        .expect("set preference");
    assert_eq!(
        storage
            .load_preferences(&account("maya"))
            .expect("load preferences"),
        UserPreferences {
            values: BTreeMap::from([("show_read.feed".to_string(), serde_json::json!(true))])
        }
    );
    let local_id = local_id_for(root.path(), "maya");
    let account_path = database_path(root.path(), &local_id);
    let connection = Connection::open(&account_path).expect("account");
    let history_count: i64 = connection
        .query_row("SELECT COUNT(*) FROM refinery_schema_history", [], |row| {
            row.get(0)
        })
        .expect("account history");
    assert_eq!(
        usize::try_from(history_count).expect("history count"),
        account_runner().get_migrations().len()
    );
    assert_eq!(account_runner().get_migrations().len(), 1);
    assert_eq!(account_runner().get_migrations()[0].name(), "preferences");
    assert!(table_exists(&connection, "preferences"));
    drop(connection);
    let has_snapshot = fs::read_dir(root.path().join("accounts"))
        .expect("accounts directory")
        .flatten()
        .any(|entry| entry.file_name().to_string_lossy().contains(".pre-v"));
    assert!(!has_snapshot);
}

#[test]
fn sqlite_storage_refuses_pre_refinery_account_database_without_deleting_data() {
    for version in [1_i64, 2_i64] {
        let root = tempdir().expect("temporary directory");
        let storage = SqliteAppStorage::new(root.path().to_path_buf());
        storage
            .save_accounts(&[saved_account("maya")])
            .expect("save account");
        let local_id = local_id_for(root.path(), "maya");
        let account_path = database_path(root.path(), &local_id);
        fs::create_dir_all(account_path.parent().expect("accounts directory"))
            .expect("create accounts");
        let legacy = Connection::open(&account_path).expect("legacy account");
        legacy
            .execute_batch(
                "CREATE TABLE preferences (
                    key TEXT PRIMARY KEY,
                    value_json TEXT NOT NULL
                ) STRICT;
                INSERT INTO preferences (key, value_json) VALUES ('show_read.feed', 'true');",
            )
            .expect("legacy schema");
        if version == 2 {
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

        assert_eq!(
            storage
                .load_preferences(&account("maya"))
                .expect_err("legacy account refused"),
            StorageError::InvalidData
        );
        let connection = Connection::open(&account_path).expect("account");
        let preferences: i64 = connection
            .query_row("SELECT COUNT(*) FROM preferences", [], |row| row.get(0))
            .expect("preserved preferences");
        assert_eq!(preferences, 1);
        assert!(!table_exists(&connection, HISTORY_TABLE));
        drop(connection);
        let has_snapshot = fs::read_dir(root.path().join("accounts"))
            .expect("accounts directory")
            .flatten()
            .any(|entry| entry.file_name().to_string_lossy().contains(".pre-v"));
        assert!(!has_snapshot);
    }
}

#[test]
fn sqlite_storage_deletes_account_database_and_snapshots_on_removal() {
    let root = tempdir().expect("temporary directory");
    let storage = SqliteAppStorage::new(root.path().to_path_buf());
    storage
        .save_accounts(&[saved_account("maya"), saved_account("sam")])
        .expect("save accounts");
    storage
        .set_preference(&account("maya"), "show_read.feed", &serde_json::json!(true))
        .expect("maya preference");
    storage
        .set_preference(&account("sam"), "show_read.feed", &serde_json::json!(true))
        .expect("sam preference");
    let maya_local_id = local_id_for(root.path(), "maya");
    let sam_local_id = local_id_for(root.path(), "sam");
    let maya_path = database_path(root.path(), &maya_local_id);
    let sam_path = database_path(root.path(), &sam_local_id);
    let accounts_dir = root.path().join("accounts");
    let maya_snapshot = accounts_dir.join(format!("{maya_local_id}.db.pre-v1.bak"));
    let maya_extra_snapshot = accounts_dir.join(format!("{maya_local_id}.db.pre-v1.1.bak"));
    let sam_snapshot = accounts_dir.join(format!("{sam_local_id}.db.pre-v1.bak"));
    fs::write(&maya_snapshot, b"maya snapshot").expect("maya snapshot");
    fs::write(&maya_extra_snapshot, b"maya extra snapshot").expect("maya extra snapshot");
    fs::write(&sam_snapshot, b"sam snapshot").expect("sam snapshot");

    storage
        .delete_user_data(&account("maya"))
        .expect("delete user data");
    assert!(!maya_path.exists());
    assert!(!maya_snapshot.exists());
    assert!(!maya_extra_snapshot.exists());
    assert!(sam_path.exists());
    assert!(sam_snapshot.exists());
}
