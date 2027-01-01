use super::*;

#[test]
fn snapshot_precedes_pending_migration_on_existing_refinery_database() {
    let (root, mut connection, migrations) = metadata_with_pending_v2();
    let path = root.path().join("metadata.db");
    migrate_database(&mut connection, &path, &Runner::new(&migrations)).expect("pending migrate");
    let snapshot = Connection::open(root.path().join("metadata.db.pre-v2.bak")).expect("snapshot");
    let snapshot_history: i64 = snapshot
        .query_row("SELECT COUNT(*) FROM refinery_schema_history", [], |row| {
            row.get(0)
        })
        .expect("snapshot history");
    assert_eq!(snapshot_history, 1);
    assert!(!table_exists(&snapshot, "future_table"));
    assert_eq!(history_rows(&connection).len(), 2);
    assert!(table_exists(&connection, "future_table"));
    drop(snapshot);
    drop(connection);
}

#[test]
fn snapshot_preserves_existing_snapshot_and_avoids_overwrite() {
    let (root, mut connection, migrations) = metadata_with_pending_v2();
    let path = root.path().join("metadata.db");
    let first_snapshot = root.path().join("metadata.db.pre-v2.bak");
    fs::write(&first_snapshot, b"existing snapshot").expect("existing snapshot");

    migrate_database(&mut connection, &path, &Runner::new(&migrations)).expect("pending migrate");
    assert_eq!(
        fs::read(&first_snapshot).expect("existing snapshot preserved"),
        b"existing snapshot"
    );
    let next_snapshot = root.path().join("metadata.db.pre-v2.1.bak");
    assert!(next_snapshot.exists());
    let snapshot = Connection::open(&next_snapshot).expect("snapshot");
    let snapshot_history: i64 = snapshot
        .query_row("SELECT COUNT(*) FROM refinery_schema_history", [], |row| {
            row.get(0)
        })
        .expect("snapshot history");
    assert_eq!(snapshot_history, 1);
    assert!(!table_exists(&snapshot, "future_table"));
    drop(snapshot);
    drop(connection);
}

#[test]
fn snapshot_failure_aborts_migration() {
    let (root, mut connection, migrations) = metadata_with_pending_v2();
    let missing_parent = root.path().join("missing").join("metadata.db");
    assert_eq!(
        migrate_database(&mut connection, &missing_parent, &Runner::new(&migrations))
            .expect_err("snapshot failure"),
        StorageError::Io
    );
    assert_eq!(history_rows(&connection).len(), 1);
    assert!(!table_exists(&connection, "future_table"));
    drop(connection);
}

#[test]
fn failed_migration_is_atomic_and_maps_errors() {
    let root = tempdir().expect("temporary directory");
    let path = root.path().join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    let migrations = vec![
        Migration::unapplied("V1__ok", "CREATE TABLE ok (id INTEGER);").expect("first migration"),
        Migration::unapplied(
            "V2__broken",
            "CREATE TABLE broken (id INTEGER); INSERT INTO missing VALUES (1);",
        )
        .expect("second migration"),
    ];
    assert_eq!(
        migrate_database(&mut connection, &path, &Runner::new(&migrations))
            .expect_err("broken migration"),
        StorageError::Io
    );
    assert_eq!(history_rows(&connection).len(), 1);
    assert!(table_exists(&connection, "ok"));
    assert!(!table_exists(&connection, "broken"));
    drop(connection);
}

#[test]
fn migration_sql_rolls_back_when_history_record_fails() {
    let root = tempdir().expect("temporary directory");
    let path = root.path().join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    let migrations = vec![
        Migration::unapplied(
            "V1__first",
            "CREATE TABLE first_table (id INTEGER);
             CREATE TRIGGER fail_second_history
             BEFORE INSERT ON refinery_schema_history
             WHEN NEW.version = 2
             BEGIN
                 SELECT RAISE(ABORT, 'history failure');
             END;",
        )
        .expect("first migration"),
        Migration::unapplied("V2__second", "CREATE TABLE second_table (id INTEGER);")
            .expect("second migration"),
    ];
    assert_eq!(
        migrate_database(&mut connection, &path, &Runner::new(&migrations))
            .expect_err("history insert failure"),
        StorageError::Io
    );
    let history = history_rows(&connection);
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].0, 1);
    assert!(table_exists(&connection, "first_table"));
    assert!(!table_exists(&connection, "second_table"));
    drop(connection);
}
