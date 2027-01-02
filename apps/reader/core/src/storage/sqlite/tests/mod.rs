use std::collections::BTreeMap;
use std::fs;

use tempfile::tempdir;

use super::*;
use crate::storage::tests::test_support::{account, saved_account};

#[test]
fn sqlite_storage_persists_accounts_and_per_user_preferences() {
    let root = tempdir().expect("temporary directory");
    let storage = SqliteAppStorage::new(root.path().to_path_buf());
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

    let reopened = SqliteAppStorage::new(root.path().to_path_buf());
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
}

#[test]
fn sqlite_storage_reports_corrupt_data() {
    let root = tempdir().expect("temporary directory");
    fs::write(root.path().join(METADATA_FILE), b"not a database").expect("write corrupt");
    let storage = SqliteAppStorage::new(root.path().to_path_buf());
    assert_eq!(
        storage.load_accounts().expect_err("corrupt metadata"),
        StorageError::InvalidData
    );
}

#[test]
fn sqlite_storage_persists_pending_secret_cleanups() {
    let root = tempdir().expect("temporary directory");
    let storage = SqliteAppStorage::new(root.path().to_path_buf());
    let cleanup = PendingSecretCleanup {
        account: account("maya"),
        backend_kind: "greader".to_string(),
    };
    storage
        .save_pending_secret_cleanup(&cleanup)
        .expect("save pending cleanup");

    let reopened = SqliteAppStorage::new(root.path().to_path_buf());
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
}

#[test]
fn sqlite_storage_persists_feed_snapshot_per_account() {
    let root = tempdir().expect("temporary directory");
    let storage = SqliteAppStorage::new(root.path().to_path_buf());
    let maya = account("maya");
    let sam = account("sam");
    storage
        .save_accounts(&[saved_account("maya"), saved_account("sam")])
        .expect("save accounts");
    let snapshot = crate::FeedSnapshot {
        sources: vec![crate::Source {
            source_id: "source-1".to_string(),
            title: "Field Notes".to_string(),
            site_url: None,
            feed_url: None,
            icon_url: None,
        }],
        articles: Vec::new(),
    };
    storage
        .save_feed_snapshot(&maya, &snapshot)
        .expect("save snapshot");

    let reopened = SqliteAppStorage::new(root.path().to_path_buf());
    assert_eq!(
        reopened.load_feed_snapshot(&maya).expect("maya snapshot"),
        Some(snapshot)
    );
    assert_eq!(
        reopened.load_feed_snapshot(&sam).expect("sam snapshot"),
        None
    );

    reopened.delete_user_data(&maya).expect("delete maya");
    assert_eq!(
        reopened.load_feed_snapshot(&maya).expect("maya removed"),
        None
    );
}

#[test]
fn sqlite_storage_persists_adapter_state_per_account() {
    let root = tempdir().expect("temporary directory");
    let storage = SqliteAppStorage::new(root.path().to_path_buf());
    let maya = account("maya");
    let sam = account("sam");
    storage
        .save_accounts(&[saved_account("maya"), saved_account("sam")])
        .expect("save accounts");
    storage
        .save_adapter_state(&maya, "sync", &serde_json::json!({"token": "one"}))
        .expect("save state");

    let reopened = SqliteAppStorage::new(root.path().to_path_buf());
    assert_eq!(
        reopened
            .load_adapter_state(&maya, "sync")
            .expect("maya state"),
        Some(serde_json::json!({"token": "one"}))
    );
    assert_eq!(
        reopened
            .load_adapter_state(&sam, "sync")
            .expect("sam state"),
        None
    );

    reopened
        .save_adapter_state(&maya, "sync", &serde_json::json!({"token": "two"}))
        .expect("replace state");
    assert_eq!(
        reopened
            .load_adapter_state(&maya, "sync")
            .expect("replaced state"),
        Some(serde_json::json!({"token": "two"}))
    );

    reopened.delete_user_data(&maya).expect("delete maya");
    assert_eq!(
        reopened
            .load_adapter_state(&maya, "sync")
            .expect("maya removed"),
        None
    );
}

#[test]
fn sqlite_storage_persists_source_fetch_states_per_account() {
    let root = tempdir().expect("temporary directory");
    let storage = SqliteAppStorage::new(root.path().to_path_buf());
    let maya = account("maya");
    let sam = account("sam");
    storage
        .save_accounts(&[saved_account("maya"), saved_account("sam")])
        .expect("save accounts");
    let states = std::collections::HashMap::from([(
        "source-1".to_string(),
        crate::SourceFetchState {
            etag: Some("\"v1\"".to_string()),
            last_modified: None,
            final_url: Some("https://example.com/feed".to_string()),
        },
    )]);
    storage
        .save_source_fetch_states(&maya, &states)
        .expect("save states");

    let reopened = SqliteAppStorage::new(root.path().to_path_buf());
    assert_eq!(
        reopened
            .load_source_fetch_states(&maya)
            .expect("maya states"),
        states
    );
    assert_eq!(
        reopened
            .load_source_fetch_states(&sam)
            .expect("sam states")
            .len(),
        0
    );

    reopened.delete_user_data(&maya).expect("delete maya");
    assert_eq!(
        reopened
            .load_source_fetch_states(&maya)
            .expect("maya removed")
            .len(),
        0
    );
}
