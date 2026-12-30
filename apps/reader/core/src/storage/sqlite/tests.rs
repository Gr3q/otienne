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
