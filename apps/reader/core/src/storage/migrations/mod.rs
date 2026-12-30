use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, TransactionBehavior, params};
use sha2::{Digest, Sha256};

use crate::storage::StorageError;
use crate::storage::sqlite::map_sqlite_error;

const HISTORY_TABLE: &str = "schema_migration";

pub(crate) struct Migration {
    pub(crate) version: i64,
    pub(crate) name: &'static str,
    pub(crate) sql: &'static str,
}

impl Migration {
    fn checksum(&self) -> String {
        checksum(self.sql)
    }
}

pub(crate) struct MigrationSet {
    migrations: &'static [Migration],
    history_version: i64,
}

impl MigrationSet {
    pub(crate) fn latest_version(&self) -> i64 {
        self.migrations
            .last()
            .map_or(0, |migration| migration.version)
    }

    pub(crate) fn history_version(&self) -> i64 {
        self.history_version
    }

    pub(crate) fn migrations(&self) -> &'static [Migration] {
        self.migrations
    }
}

pub(crate) const METADATA_MIGRATIONS: MigrationSet = MigrationSet {
    migrations: &[
        Migration {
            version: 1,
            name: "accounts",
            sql: include_str!("metadata/V1__accounts.sql"),
        },
        Migration {
            version: 2,
            name: "active_account",
            sql: include_str!("metadata/V2__active_account.sql"),
        },
        Migration {
            version: 3,
            name: "account_stored_access",
            sql: include_str!("metadata/V3__account_stored_access.sql"),
        },
        Migration {
            version: 4,
            name: "pending_secret_cleanup",
            sql: include_str!("metadata/V4__pending_secret_cleanup.sql"),
        },
        Migration {
            version: 5,
            name: "schema_migration",
            sql: include_str!("metadata/V5__schema_migration.sql"),
        },
    ],
    history_version: 5,
};

pub(crate) const ACCOUNT_MIGRATIONS: MigrationSet = MigrationSet {
    migrations: &[
        Migration {
            version: 1,
            name: "preferences",
            sql: include_str!("account/V1__preferences.sql"),
        },
        Migration {
            version: 2,
            name: "schema_migration",
            sql: include_str!("account/V2__schema_migration.sql"),
        },
    ],
    history_version: 2,
};

pub(crate) fn migrate(
    connection: &mut Connection,
    database_path: &Path,
    set: &MigrationSet,
) -> Result<(), StorageError> {
    validate_migration_set(set)?;
    let user_version = schema_version(connection)?;
    let latest = set.latest_version();
    if user_version < 0 || user_version > latest {
        return Err(StorageError::InvalidData);
    }
    let has_history = table_exists(connection, HISTORY_TABLE)?;
    if has_history {
        if user_version < set.history_version() {
            return Err(StorageError::InvalidData);
        }
        validate_history(connection, set.migrations(), user_version)?;
    } else if user_version >= set.history_version() {
        return Err(StorageError::InvalidData);
    }

    let pending: Vec<&Migration> = set
        .migrations()
        .iter()
        .filter(|migration| migration.version > user_version)
        .collect();
    if pending.is_empty() {
        return Ok(());
    }

    if user_version > 0 || database_has_objects(connection)? {
        let target_version = pending.last().map_or(latest, |migration| migration.version);
        let snapshot = next_snapshot_path(database_path, target_version)?;
        snapshot_database(connection, &snapshot)?;
    }

    for migration in pending {
        apply_migration(connection, set.migrations(), migration)?;
    }
    Ok(())
}

fn validate_migration_set(set: &MigrationSet) -> Result<(), StorageError> {
    if set.migrations.is_empty() {
        return Err(StorageError::InvalidData);
    }
    let mut has_history_migration = false;
    for (index, migration) in set.migrations.iter().enumerate() {
        let expected = i64::try_from(index).map_err(|_| StorageError::InvalidData)? + 1;
        if migration.version != expected {
            return Err(StorageError::InvalidData);
        }
        if migration.version == set.history_version {
            has_history_migration = true;
        }
    }
    if has_history_migration {
        Ok(())
    } else {
        Err(StorageError::InvalidData)
    }
}

fn schema_version(connection: &Connection) -> Result<i64, StorageError> {
    connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|error| map_sqlite_error(&error))
}

fn table_exists(connection: &Connection, table: &str) -> Result<bool, StorageError> {
    let count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            params![table],
            |row| row.get(0),
        )
        .map_err(|error| map_sqlite_error(&error))?;
    Ok(count > 0)
}

fn database_has_objects(connection: &Connection) -> Result<bool, StorageError> {
    let count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name NOT LIKE 'sqlite_%'",
            [],
            |row| row.get(0),
        )
        .map_err(|error| map_sqlite_error(&error))?;
    Ok(count > 0)
}

fn validate_history(
    connection: &Connection,
    migrations: &[Migration],
    user_version: i64,
) -> Result<(), StorageError> {
    let expected = usize::try_from(user_version).map_err(|_| StorageError::InvalidData)?;
    let mut statement = connection
        .prepare("SELECT version, name, checksum FROM schema_migration ORDER BY version")
        .map_err(|error| map_sqlite_error(&error))?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .map_err(|error| map_sqlite_error(&error))?;
    let mut count = 0usize;
    for row in rows {
        let (version, name, checksum) = row.map_err(|error| map_sqlite_error(&error))?;
        let migration = migrations.get(count).ok_or(StorageError::InvalidData)?;
        if migration.version != version
            || migration.name != name
            || migration.checksum() != checksum
        {
            return Err(StorageError::InvalidData);
        }
        count += 1;
    }
    if count != expected {
        return Err(StorageError::InvalidData);
    }
    Ok(())
}

fn next_snapshot_path(database_path: &Path, target_version: i64) -> Result<PathBuf, StorageError> {
    let file_name = database_path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(StorageError::InvalidData)?;
    let first = database_path.with_file_name(format!("{file_name}.pre-v{target_version}.bak"));
    if !first.exists() {
        return Ok(first);
    }
    let mut suffix = 1u64;
    loop {
        let candidate =
            database_path.with_file_name(format!("{file_name}.pre-v{target_version}.{suffix}.bak"));
        if !candidate.exists() {
            return Ok(candidate);
        }
        suffix = suffix.checked_add(1).ok_or(StorageError::Io)?;
    }
}

fn snapshot_database(connection: &Connection, target: &Path) -> Result<(), StorageError> {
    let target_text = target.to_str().ok_or(StorageError::Io)?;
    if let Err(error) = connection.execute("VACUUM INTO ?1", params![target_text]) {
        let _ = fs::remove_file(target);
        return Err(map_sqlite_error(&error));
    }
    Ok(())
}

fn apply_migration(
    connection: &mut Connection,
    migrations: &[Migration],
    migration: &Migration,
) -> Result<(), StorageError> {
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|error| map_sqlite_error(&error))?;
    let had_history = table_exists(&transaction, HISTORY_TABLE)?;
    transaction
        .execute_batch(migration.sql)
        .map_err(|error| map_sqlite_error(&error))?;
    let history_exists_after = table_exists(&transaction, HISTORY_TABLE)?;
    if history_exists_after {
        if had_history {
            insert_history_row(&transaction, migration)?;
        } else {
            for applied in migrations
                .iter()
                .filter(|known| known.version <= migration.version)
            {
                insert_history_row(&transaction, applied)?;
            }
        }
    }
    transaction
        .execute_batch(&format!("PRAGMA user_version = {};", migration.version))
        .map_err(|error| map_sqlite_error(&error))?;
    transaction
        .commit()
        .map_err(|error| map_sqlite_error(&error))
}

fn insert_history_row(connection: &Connection, migration: &Migration) -> Result<(), StorageError> {
    connection
        .execute(
            "INSERT INTO schema_migration (version, name, checksum) VALUES (?1, ?2, ?3)",
            params![migration.version, migration.name, migration.checksum()],
        )
        .map_err(|error| map_sqlite_error(&error))?;
    Ok(())
}

fn checksum(sql: &str) -> String {
    use std::fmt::Write as _;

    let digest = Sha256::digest(sql.as_bytes());
    let mut output = String::with_capacity(digest.len() * 2);
    for byte in digest {
        write!(&mut output, "{byte:02x}").expect("writing checksum to a String cannot fail");
    }
    output
}

#[cfg(test)]
mod tests {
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
            migrate(&mut connection, &path, &METADATA_MIGRATIONS)
                .expect_err("newer metadata version"),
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
            migrate(&mut connection, &path, &METADATA_MIGRATIONS)
                .expect_err("missing history table"),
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
}
