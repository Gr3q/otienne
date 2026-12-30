use std::fs;

use refinery::Migration;
use rusqlite::Connection;

use super::*;
use crate::storage::test_support::temporary_directory;

fn history_rows(connection: &Connection) -> Vec<(i32, String, String, String)> {
    let mut statement = connection
        .prepare(
            "SELECT version, name, applied_on, checksum
             FROM refinery_schema_history
             ORDER BY version",
        )
        .expect("history statement");
    statement
        .query_map([], |row| {
            Ok((
                row.get::<_, i32>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })
        .expect("history rows")
        .collect::<Result<_, _>>()
        .expect("history data")
}

fn assert_history_matches(connection: &Connection, runner: &Runner) {
    let rows = history_rows(connection);
    let migrations = runner.get_migrations();
    assert_eq!(rows.len(), migrations.len());
    for (row, migration) in rows.iter().zip(migrations) {
        assert_eq!(row.0, migration.version());
        assert_eq!(row.1, migration.name());
        assert_ne!(row.2.len(), 0);
        assert_eq!(row.3, migration.checksum().to_string());
    }
}

fn snapshot_names(root: &Path) -> Vec<String> {
    fs::read_dir(root)
        .expect("read root")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains(".pre-v"))
        .collect()
}

#[test]
fn fresh_metadata_database_applies_migrations_and_records_history() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    migrate_metadata(&mut connection, &path).expect("migrate");
    assert_history_matches(&connection, &metadata_runner());
    assert_eq!(snapshot_names(&root).len(), 0);

    migrate_metadata(&mut connection, &path).expect("reopen migrate");
    assert_eq!(
        history_rows(&connection).len(),
        metadata_runner().get_migrations().len()
    );
    assert_eq!(snapshot_names(&root).len(), 0);
    drop(connection);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn fresh_account_database_applies_migrations_and_records_history() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("account.db");
    let mut connection = Connection::open(&path).expect("account");
    migrate_account(&mut connection, &path).expect("migrate");
    assert_history_matches(&connection, &account_runner());
    let preferences_table: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'preferences'",
            [],
            |row| row.get(0),
        )
        .expect("preferences table");
    assert_eq!(preferences_table, 1);
    assert_eq!(snapshot_names(&root).len(), 0);
    drop(connection);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn rejects_newer_database_version() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    connection
        .execute_batch("PRAGMA user_version = 6;")
        .expect("newer version");
    assert_eq!(
        migrate_metadata(&mut connection, &path).expect_err("newer metadata version"),
        StorageError::InvalidData
    );
    drop(connection);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn rejects_divergent_or_missing_migration_history() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    migrate_metadata(&mut connection, &path).expect("migrate");
    let migrations = metadata_runner().get_migrations().clone();
    let second = &migrations[1];
    assert_eq!(second.version(), 2);

    connection
        .execute(
            "UPDATE refinery_schema_history SET checksum = 'tampered' WHERE version = 2",
            [],
        )
        .expect("tamper checksum");
    assert_eq!(
        migrate_metadata(&mut connection, &path).expect_err("malformed checksum"),
        StorageError::InvalidData
    );
    connection
        .execute(
            "UPDATE refinery_schema_history SET checksum = '0' WHERE version = 2",
            [],
        )
        .expect("divergent checksum");
    assert_eq!(
        migrate_metadata(&mut connection, &path).expect_err("divergent checksum"),
        StorageError::InvalidData
    );
    connection
        .execute(
            "UPDATE refinery_schema_history SET checksum = ?1, name = 'wrong' WHERE version = 2",
            params![second.checksum().to_string()],
        )
        .expect("tamper name");
    assert_eq!(
        migrate_metadata(&mut connection, &path).expect_err("divergent name"),
        StorageError::InvalidData
    );
    connection
        .execute(
            "UPDATE refinery_schema_history SET name = ?1 WHERE version = 2",
            params![second.name()],
        )
        .expect("restore name");
    connection
        .execute("DELETE FROM refinery_schema_history WHERE version = 2", [])
        .expect("remove history row");
    assert_eq!(
        migrate_metadata(&mut connection, &path).expect_err("missing migration"),
        StorageError::InvalidData
    );
    drop(connection);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn rejects_future_applied_migration() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    migrate_metadata(&mut connection, &path).expect("migrate");
    connection
        .execute(
            "INSERT INTO refinery_schema_history (version, name, applied_on, checksum)
             VALUES (99, 'future', '2026-01-01T00:00:00Z', '1')",
            [],
        )
        .expect("future history");
    assert_eq!(
        migrate_metadata(&mut connection, &path).expect_err("future migration"),
        StorageError::InvalidData
    );
    drop(connection);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn snapshot_preserves_existing_snapshot_and_avoids_overwrite() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    connection
        .execute_batch(
            "CREATE TABLE legacy (id INTEGER);
             PRAGMA user_version = 4;",
        )
        .expect("legacy metadata");
    let first_snapshot = root.join("metadata.db.pre-v4.bak");
    fs::write(&first_snapshot, b"existing snapshot").expect("existing snapshot");

    migrate_metadata(&mut connection, &path).expect("migrate");
    assert_eq!(
        fs::read(&first_snapshot).expect("existing snapshot preserved"),
        b"existing snapshot"
    );
    let next_snapshot = root.join("metadata.db.pre-v4.1.bak");
    assert!(next_snapshot.exists());
    let snapshot = Connection::open(&next_snapshot).expect("snapshot");
    let snapshot_version: i64 = snapshot
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("snapshot version");
    assert_eq!(snapshot_version, 4);
    let legacy_table: i64 = snapshot
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'legacy'",
            [],
            |row| row.get(0),
        )
        .expect("snapshot legacy table");
    assert_eq!(legacy_table, 1);
    drop(snapshot);
    drop(connection);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn snapshot_precedes_pending_migration_on_existing_refinery_database() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    migrate_metadata(&mut connection, &path).expect("initial migrate");
    connection
        .execute_batch(
            "DROP TABLE pending_secret_cleanup;
             DELETE FROM refinery_schema_history WHERE version = 4;",
        )
        .expect("prepare pending migration");

    migrate_metadata(&mut connection, &path).expect("pending migrate");
    let snapshot = Connection::open(root.join("metadata.db.pre-v4.bak")).expect("snapshot");
    let snapshot_history: i64 = snapshot
        .query_row("SELECT COUNT(*) FROM refinery_schema_history", [], |row| {
            row.get(0)
        })
        .expect("snapshot history");
    assert_eq!(snapshot_history, 3);
    let snapshot_pending: i64 = snapshot
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master
             WHERE type = 'table' AND name = 'pending_secret_cleanup'",
            [],
            |row| row.get(0),
        )
        .expect("snapshot pending table");
    assert_eq!(snapshot_pending, 0);
    assert_eq!(
        history_rows(&connection).len(),
        metadata_runner().get_migrations().len()
    );
    drop(snapshot);
    drop(connection);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn snapshot_failure_aborts_migration() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    connection
        .execute_batch(
            "CREATE TABLE legacy (id INTEGER);
             PRAGMA user_version = 4;",
        )
        .expect("legacy metadata");
    let missing_parent = root.join("missing").join("metadata.db");
    assert_eq!(
        migrate_metadata(&mut connection, &missing_parent).expect_err("snapshot failure"),
        StorageError::Io
    );
    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("user version");
    assert_eq!(version, 4);
    let history_table: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master
             WHERE type = 'table' AND name = 'refinery_schema_history'",
            [],
            |row| row.get(0),
        )
        .expect("history table");
    assert_eq!(history_table, 0);
    drop(connection);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn failed_migration_is_atomic_and_maps_errors() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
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
        migrate_database(
            &mut connection,
            &path,
            Runner::new(&migrations),
            DatabaseKind::Metadata
        )
        .expect_err("broken migration"),
        StorageError::Io
    );
    assert_eq!(history_rows(&connection).len(), 1);
    let ok_table: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'ok'",
            [],
            |row| row.get(0),
        )
        .expect("ok table");
    assert_eq!(ok_table, 1);
    let broken_table: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'broken'",
            [],
            |row| row.get(0),
        )
        .expect("broken table");
    assert_eq!(broken_table, 0);
    drop(connection);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn migration_sql_rolls_back_when_history_record_fails() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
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
        migrate_database(
            &mut connection,
            &path,
            Runner::new(&migrations),
            DatabaseKind::Metadata
        )
        .expect_err("history insert failure"),
        StorageError::Io
    );
    let history = history_rows(&connection);
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].0, 1);
    let first_table: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'first_table'",
            [],
            |row| row.get(0),
        )
        .expect("first table");
    assert_eq!(first_table, 1);
    let second_table: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'second_table'",
            [],
            |row| row.get(0),
        )
        .expect("second table");
    assert_eq!(second_table, 0);
    drop(connection);
    let _ = fs::remove_dir_all(root);
}
