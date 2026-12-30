use std::fs;
use std::path::{Path, PathBuf};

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

fn metadata_with_pending_v2() -> (PathBuf, Connection, Vec<Migration>) {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    let first = metadata_runner().get_migrations()[0].clone();
    let second = Migration::unapplied("V2__future", "CREATE TABLE future_table (id INTEGER);")
        .expect("future migration");
    migrate_database(
        &mut connection,
        &path,
        &Runner::new(std::slice::from_ref(&first)),
    )
    .expect("initial migrate");
    (root, connection, vec![first, second])
}

#[test]
fn fresh_metadata_database_applies_migrations_and_records_history() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    migrate_metadata(&mut connection, &path).expect("migrate");
    assert_history_matches(&connection, &metadata_runner());
    assert_eq!(metadata_runner().get_migrations().len(), 1);
    assert_eq!(metadata_runner().get_migrations()[0].name(), "initial");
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
    assert_eq!(snapshot_names(&root).len(), 0);

    migrate_metadata(&mut connection, &path).expect("reopen migrate");
    assert_eq!(history_rows(&connection).len(), 1);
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
    assert_eq!(account_runner().get_migrations().len(), 1);
    assert_eq!(account_runner().get_migrations()[0].name(), "preferences");
    assert!(table_exists(&connection, "preferences"));
    assert_eq!(snapshot_names(&root).len(), 0);
    drop(connection);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn rejects_pre_refinery_metadata_database_without_deleting_data() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    connection
        .execute_batch(
            "CREATE TABLE accounts (
                connection_id TEXT NOT NULL,
                user_id TEXT NOT NULL,
                local_id TEXT NOT NULL UNIQUE,
                service_id TEXT NOT NULL,
                backend_kind TEXT NOT NULL,
                display_address TEXT NOT NULL,
                identity_json TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                PRIMARY KEY (connection_id, user_id)
            ) STRICT;
            INSERT INTO accounts VALUES (
                'connection', 'maya', 'local', 'freshrss-greader', 'greader',
                'https://reader.example', '{}', 1
            );
            PRAGMA user_version = 1;",
        )
        .expect("legacy metadata");
    assert_eq!(
        migrate_metadata(&mut connection, &path).expect_err("legacy metadata refused"),
        StorageError::InvalidData
    );
    let rows: i64 = connection
        .query_row("SELECT COUNT(*) FROM accounts", [], |row| row.get(0))
        .expect("accounts preserved");
    assert_eq!(rows, 1);
    assert!(!table_exists(&connection, HISTORY_TABLE));
    assert_eq!(snapshot_names(&root).len(), 0);
    drop(connection);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn rejects_pre_refinery_account_database_without_deleting_data() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("account.db");
    let mut connection = Connection::open(&path).expect("account");
    connection
        .execute_batch(
            "CREATE TABLE preferences (
                key TEXT PRIMARY KEY,
                value_json TEXT NOT NULL
            ) STRICT;
            INSERT INTO preferences (key, value_json) VALUES ('show_read.feed', 'true');
            PRAGMA user_version = 1;",
        )
        .expect("legacy account");
    assert_eq!(
        migrate_account(&mut connection, &path).expect_err("legacy account refused"),
        StorageError::InvalidData
    );
    let rows: i64 = connection
        .query_row("SELECT COUNT(*) FROM preferences", [], |row| row.get(0))
        .expect("preferences preserved");
    assert_eq!(rows, 1);
    assert!(!table_exists(&connection, HISTORY_TABLE));
    assert_eq!(snapshot_names(&root).len(), 0);
    drop(connection);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn rejects_divergent_migration_history() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    migrate_metadata(&mut connection, &path).expect("migrate");
    let migration = metadata_runner().get_migrations()[0].clone();

    connection
        .execute(
            "UPDATE refinery_schema_history SET checksum = 'tampered' WHERE version = 1",
            [],
        )
        .expect("tamper checksum");
    assert_eq!(
        migrate_metadata(&mut connection, &path).expect_err("malformed checksum"),
        StorageError::InvalidData
    );
    connection
        .execute(
            "UPDATE refinery_schema_history SET checksum = '0' WHERE version = 1",
            [],
        )
        .expect("divergent checksum");
    assert_eq!(
        migrate_metadata(&mut connection, &path).expect_err("divergent checksum"),
        StorageError::InvalidData
    );
    connection
        .execute(
            "UPDATE refinery_schema_history SET checksum = ?1, name = 'wrong' WHERE version = 1",
            params![migration.checksum().to_string()],
        )
        .expect("tamper name");
    assert_eq!(
        migrate_metadata(&mut connection, &path).expect_err("divergent name"),
        StorageError::InvalidData
    );
    drop(connection);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn rejects_missing_applied_migration() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    let migrations = vec![
        Migration::unapplied("V1__first", "CREATE TABLE first_table (id INTEGER);")
            .expect("first migration"),
        Migration::unapplied("V2__second", "CREATE TABLE second_table (id INTEGER);")
            .expect("second migration"),
    ];
    migrate_database(&mut connection, &path, &Runner::new(&migrations)).expect("migrate");
    assert_eq!(
        migrate_database(&mut connection, &path, &Runner::new(&migrations[..1]))
            .expect_err("missing applied migration"),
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
fn snapshot_precedes_pending_migration_on_existing_refinery_database() {
    let (root, mut connection, migrations) = metadata_with_pending_v2();
    let path = root.join("metadata.db");
    migrate_database(&mut connection, &path, &Runner::new(&migrations)).expect("pending migrate");
    let snapshot = Connection::open(root.join("metadata.db.pre-v2.bak")).expect("snapshot");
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
    let _ = fs::remove_dir_all(root);
}

#[test]
fn snapshot_preserves_existing_snapshot_and_avoids_overwrite() {
    let (root, mut connection, migrations) = metadata_with_pending_v2();
    let path = root.join("metadata.db");
    let first_snapshot = root.join("metadata.db.pre-v2.bak");
    fs::write(&first_snapshot, b"existing snapshot").expect("existing snapshot");

    migrate_database(&mut connection, &path, &Runner::new(&migrations)).expect("pending migrate");
    assert_eq!(
        fs::read(&first_snapshot).expect("existing snapshot preserved"),
        b"existing snapshot"
    );
    let next_snapshot = root.join("metadata.db.pre-v2.1.bak");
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
    let _ = fs::remove_dir_all(root);
}

#[test]
fn snapshot_failure_aborts_migration() {
    let (root, mut connection, migrations) = metadata_with_pending_v2();
    let missing_parent = root.join("missing").join("metadata.db");
    assert_eq!(
        migrate_database(&mut connection, &missing_parent, &Runner::new(&migrations))
            .expect_err("snapshot failure"),
        StorageError::Io
    );
    assert_eq!(history_rows(&connection).len(), 1);
    assert!(!table_exists(&connection, "future_table"));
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
        migrate_database(&mut connection, &path, &Runner::new(&migrations))
            .expect_err("broken migration"),
        StorageError::Io
    );
    assert_eq!(history_rows(&connection).len(), 1);
    assert!(table_exists(&connection, "ok"));
    assert!(!table_exists(&connection, "broken"));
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
    let _ = fs::remove_dir_all(root);
}
