use super::*;
use tempfile::tempdir;

#[test]
fn users_get_stable_opaque_ids_across_sessions() {
    let directory = tempdir().expect("temporary directory");
    let path = directory.path().join("local").join("auth.db");
    let store = SessionStore::new(path.clone());

    let first = store
        .start_session("alice", "session-1")
        .expect("start first");
    assert_ne!(first.user_id, "alice");
    assert!(Uuid::parse_str(&first.user_id).is_ok());
    let second = store
        .start_session("bob", "session-2")
        .expect("start second");
    assert_ne!(second.user_id, first.user_id);

    let reopened = SessionStore::new(path);
    assert_eq!(
        reopened.find_session(&first.user_id).expect("find first"),
        Some(first.clone())
    );

    reopened
        .delete_session(&first.user_id)
        .expect("end first session");
    assert_eq!(reopened.find_session(&first.user_id).expect("find"), None);
    let restarted = reopened
        .start_session("alice", "session-3")
        .expect("restart first");
    assert_eq!(restarted.user_id, first.user_id);
    assert_eq!(
        reopened.find_session(&second.user_id).expect("find second"),
        Some(second)
    );
}

#[test]
fn fresh_database_records_refinery_history() {
    let directory = tempdir().expect("temporary directory");
    let path = directory.path().join("auth.db");
    let store = SessionStore::new(path);
    let connection = store.open().expect("open migrated database");
    let count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM refinery_schema_history WHERE version = 1",
            [],
            |row| row.get(0),
        )
        .expect("history row");
    assert_eq!(count, 1);
}

#[test]
fn pre_refinery_database_is_rejected() {
    let directory = tempdir().expect("temporary directory");
    let path = directory.path().join("auth.db");
    let connection = Connection::open(&path).expect("create database");
    connection
        .execute_batch("CREATE TABLE legacy_sessions (user_id TEXT PRIMARY KEY);")
        .expect("legacy table");
    drop(connection);

    let store = SessionStore::new(path);
    let error = store
        .find_session("user")
        .expect_err("pre-refinery database");
    assert_eq!(error.category, AuthErrorCategory::Internal);
}

#[test]
fn removing_user_scrubs_migration_snapshots() {
    let directory = tempdir().expect("temporary directory");
    let path = directory.path().join("local").join("auth.db");
    let store = SessionStore::new(path.clone());
    let alice = store
        .start_session("alice", "session-1")
        .expect("start alice");
    let bob = store.start_session("bob", "session-2").expect("start bob");
    let snapshot = directory.path().join("local").join("auth.db.pre-v2.bak");
    {
        let connection = store.open().expect("open database");
        let snapshot_text = snapshot.to_str().expect("snapshot path");
        connection
            .execute("VACUUM INTO ?1", params![snapshot_text])
            .expect("create snapshot");
    }

    store.remove_user(&alice.user_id).expect("remove alice");
    assert_eq!(
        store.find_session(&alice.user_id).expect("find alice"),
        None
    );
    let snapshot_connection = Connection::open(&snapshot).expect("open snapshot");
    let alice_users: i64 = snapshot_connection
        .query_row(
            "SELECT COUNT(*) FROM local_users WHERE user_id = ?1",
            params![alice.user_id],
            |row| row.get(0),
        )
        .expect("count alice users");
    let alice_sessions: i64 = snapshot_connection
        .query_row(
            "SELECT COUNT(*) FROM local_sessions WHERE user_id = ?1",
            params![alice.user_id],
            |row| row.get(0),
        )
        .expect("count alice sessions");
    let bob_users: i64 = snapshot_connection
        .query_row(
            "SELECT COUNT(*) FROM local_users WHERE user_id = ?1",
            params![bob.user_id],
            |row| row.get(0),
        )
        .expect("count bob users");
    assert_eq!(alice_users, 0);
    assert_eq!(alice_sessions, 0);
    assert_eq!(bob_users, 1);
    let recreated = store
        .start_session("alice", "session-3")
        .expect("recreate alice");
    assert_ne!(recreated.user_id, alice.user_id);
}
