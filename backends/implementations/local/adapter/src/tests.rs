use std::sync::Arc;

use otium_reader_core::{AppStorage, ConnectionId, SavedAccount, SqliteAppStorage};
use tempfile::tempdir;

use super::*;
use otium_reader_core::{AccountRef, Session, SessionRef, UserIdentity};

fn scope(user_id: &str) -> BackendScope {
    BackendScope {
        account: AccountRef {
            connection_id: ConnectionId("local".to_string()),
            user_id: user_id.to_string(),
        },
        session: Session {
            session_ref: SessionRef("local-session".to_string()),
            connection_id: ConnectionId("local".to_string()),
            identity: UserIdentity {
                user_id: user_id.to_string(),
                display_name: Some(user_id.to_string()),
                username: Some(user_id.to_string()),
                avatar: None,
            },
        },
    }
}

fn storage_for(user_id: &str) -> (tempfile::TempDir, Arc<SqliteAppStorage>) {
    let directory = tempdir().expect("temporary directory");
    let storage = Arc::new(SqliteAppStorage::new(directory.path().to_path_buf()));
    let scope = scope(user_id);
    storage
        .save_accounts(&[SavedAccount {
            account: scope.account,
            service_id: "local".to_string(),
            backend_kind: "local".to_string(),
            display_address: String::new(),
            identity: scope.session.identity,
            has_stored_access: true,
        }])
        .expect("save account");
    (directory, storage)
}

#[tokio::test]
async fn local_adapter_seeds_and_lists_fixture_sources() {
    let (_directory, storage) = storage_for("maya");
    let adapter = LocalBackendAdapter::new(storage, true).expect("adapter");
    let scope = scope("maya");
    let sources = adapter.list_sources(&scope).await.expect("sources");
    assert_eq!(sources.len(), 6);
    let page = adapter
        .list_feed(
            &scope,
            &FeedQuery {
                show_read: false,
                cursor: None,
                limit: Some(10),
            },
        )
        .await
        .expect("page");
    assert_eq!(page.items.len(), 10);
    assert!(page.next_cursor.is_some());
}

#[tokio::test]
async fn local_adapter_without_seed_stays_empty() {
    let (_directory, storage) = storage_for("maya");
    let adapter = LocalBackendAdapter::new(storage, false).expect("adapter");
    let scope = scope("maya");
    assert_eq!(
        adapter.list_sources(&scope).await.expect("sources").len(),
        0
    );
    assert_eq!(
        adapter
            .list_feed(
                &scope,
                &FeedQuery {
                    show_read: false,
                    cursor: None,
                    limit: None,
                },
            )
            .await
            .expect("page")
            .items
            .len(),
        0
    );
}

#[tokio::test]
async fn local_adapter_ensure_initial_snapshot_seeds_the_fixture_once() {
    let (_directory, storage) = storage_for("maya");
    let adapter_storage: Arc<dyn AppStorage> = storage.clone();
    let adapter = LocalBackendAdapter::new(adapter_storage, true).expect("adapter");
    let scope = scope("maya");

    adapter
        .ensure_initial_snapshot(&scope)
        .await
        .expect("initial snapshot");

    let snapshot = storage
        .load_feed_snapshot(&scope.account)
        .expect("snapshot load")
        .expect("saved snapshot");
    assert_eq!(snapshot.sources.len(), 6);

    adapter
        .ensure_initial_snapshot(&scope)
        .await
        .expect("second initial snapshot");
}
