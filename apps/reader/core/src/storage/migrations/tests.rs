use super::*;
use crate::storage::test_support::temporary_directory;

fn history_rows(connection: &Connection) -> Vec<(i64, String, String)> {
    let mut statement = connection
        .prepare("SELECT version, name, checksum FROM schema_migration ORDER BY version")
        .expect("history statement");
    statement
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .expect("history rows")
        .collect::<Result<_, _>>()
        .expect("history data")
}

fn assert_history_matches(connection: &Connection, set: &MigrationSet) {
    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("user version");
    assert_eq!(version, set.latest_version());
    let rows = history_rows(connection);
    assert_eq!(rows.len(), set.migrations().len());
    for (row, migration) in rows.iter().zip(set.migrations()) {
        assert_eq!(row.0, migration.version);
        assert_eq!(row.1, migration.name);
        assert_eq!(row.2, migration.checksum());
        assert_eq!(row.2.len(), 64);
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
fn fresh_database_applies_migrations_and_records_history_checksums() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    migrate(&mut connection, &path, &METADATA_MIGRATIONS).expect("migrate");
    assert_history_matches(&connection, &METADATA_MIGRATIONS);
    assert_eq!(snapshot_names(&root).len(), 0);

    migrate(&mut connection, &path, &METADATA_MIGRATIONS).expect("reopen migrate");
    assert_eq!(
        history_rows(&connection).len(),
        METADATA_MIGRATIONS.migrations().len()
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
    migrate(&mut connection, &path, &ACCOUNT_MIGRATIONS).expect("migrate");
    assert_history_matches(&connection, &ACCOUNT_MIGRATIONS);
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
        migrate(&mut connection, &path, &METADATA_MIGRATIONS).expect_err("newer metadata version"),
        StorageError::InvalidData
    );
    drop(connection);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn rejects_tampered_migration_history() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    migrate(&mut connection, &path, &METADATA_MIGRATIONS).expect("migrate");

    connection
        .execute(
            "UPDATE schema_migration SET checksum = 'bad' WHERE version = 2",
            [],
        )
        .expect("tamper checksum");
    assert_eq!(
        migrate(&mut connection, &path, &METADATA_MIGRATIONS).expect_err("tampered checksum"),
        StorageError::InvalidData
    );
    connection
        .execute(
            "UPDATE schema_migration SET checksum = ?1, name = 'wrong' WHERE version = 2",
            params![METADATA_MIGRATIONS.migrations()[1].checksum()],
        )
        .expect("tamper name");
    assert_eq!(
        migrate(&mut connection, &path, &METADATA_MIGRATIONS).expect_err("tampered name"),
        StorageError::InvalidData
    );
    connection
        .execute(
            "UPDATE schema_migration SET name = ?1 WHERE version = 2",
            params![METADATA_MIGRATIONS.migrations()[1].name],
        )
        .expect("restore name");
    connection
        .execute("DELETE FROM schema_migration WHERE version = 3", [])
        .expect("remove history row");
    assert_eq!(
        migrate(&mut connection, &path, &METADATA_MIGRATIONS).expect_err("missing history row"),
        StorageError::InvalidData
    );
    drop(connection);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn rejects_inconsistent_user_version_and_history_table_presence() {
    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    connection
        .execute_batch("PRAGMA user_version = 5;")
        .expect("set version");
    assert_eq!(
        migrate(&mut connection, &path, &METADATA_MIGRATIONS).expect_err("missing history table"),
        StorageError::InvalidData
    );
    drop(connection);
    let _ = fs::remove_dir_all(root);

    let root = temporary_directory();
    fs::create_dir_all(&root).expect("create root");
    let path = root.join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    connection
        .execute_batch(
            "CREATE TABLE schema_migration (
                version INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                checksum TEXT NOT NULL
            ) STRICT;
            PRAGMA user_version = 4;",
        )
        .expect("premature history table");
    assert_eq!(
        migrate(&mut connection, &path, &METADATA_MIGRATIONS)
            .expect_err("history table before history migration"),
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
    let first_snapshot = root.join("metadata.db.pre-v5.bak");
    fs::write(&first_snapshot, b"existing snapshot").expect("existing snapshot");

    migrate(&mut connection, &path, &METADATA_MIGRATIONS).expect("migrate");
    assert_eq!(
        fs::read(&first_snapshot).expect("existing snapshot preserved"),
        b"existing snapshot"
    );
    let next_snapshot = root.join("metadata.db.pre-v5.1.bak");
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
fn snapshot_failure_aborts_migration_without_advancing_version() {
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
        migrate(&mut connection, &missing_parent, &METADATA_MIGRATIONS)
            .expect_err("snapshot failure"),
        StorageError::Io
    );
    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("user version");
    assert_eq!(version, 4);
    let history_table: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'schema_migration'",
            [],
            |row| row.get(0),
        )
        .expect("history table");
    assert_eq!(history_table, 0);
    drop(connection);
    let _ = fs::remove_dir_all(root);
}
