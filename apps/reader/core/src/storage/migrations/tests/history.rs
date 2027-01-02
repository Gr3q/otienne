use super::*;

#[test]
fn fresh_metadata_database_applies_migrations_and_records_history() {
    let root = tempdir().expect("temporary directory");
    let path = root.path().join("metadata.db");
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
    assert_eq!(snapshot_names(root.path()).len(), 0);

    migrate_metadata(&mut connection, &path).expect("reopen migrate");
    assert_eq!(history_rows(&connection).len(), 1);
    assert_eq!(snapshot_names(root.path()).len(), 0);
    drop(connection);
}

#[test]
fn fresh_account_database_applies_migrations_and_records_history() {
    let root = tempdir().expect("temporary directory");
    let path = root.path().join("account.db");
    let mut connection = Connection::open(&path).expect("account");
    migrate_account(&mut connection, &path).expect("migrate");
    assert_history_matches(&connection, &account_runner());
    assert_eq!(account_runner().get_migrations().len(), 1);
    assert_eq!(account_runner().get_migrations()[0].name(), "preferences");
    assert!(table_exists(&connection, "preferences"));
    assert!(table_exists(&connection, "feed_snapshot"));
    assert!(table_exists(&connection, "source_fetch_state"));
    assert!(table_exists(&connection, "adapter_state"));
    assert_eq!(snapshot_names(root.path()).len(), 0);
    drop(connection);
}

#[test]
fn rejects_pre_refinery_metadata_database_without_deleting_data() {
    let root = tempdir().expect("temporary directory");
    let path = root.path().join("metadata.db");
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
    assert_eq!(snapshot_names(root.path()).len(), 0);
    drop(connection);
}

#[test]
fn rejects_pre_refinery_account_database_without_deleting_data() {
    let root = tempdir().expect("temporary directory");
    let path = root.path().join("account.db");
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
    assert_eq!(snapshot_names(root.path()).len(), 0);
    drop(connection);
}

#[test]
fn rejects_divergent_migration_history() {
    let root = tempdir().expect("temporary directory");
    let path = root.path().join("metadata.db");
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
}

#[test]
fn rejects_missing_applied_migration() {
    let root = tempdir().expect("temporary directory");
    let path = root.path().join("metadata.db");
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
}

#[test]
fn rejects_future_applied_migration() {
    let root = tempdir().expect("temporary directory");
    let path = root.path().join("metadata.db");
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
}
