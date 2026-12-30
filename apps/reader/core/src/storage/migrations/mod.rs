use std::fs;
use std::path::{Path, PathBuf};

use refinery::error::Kind;
use refinery::{Error as RefineryError, Runner, Target};
use rusqlite::{Connection, params};

use crate::storage::StorageError;
use crate::storage::sqlite::map_sqlite_error;

mod driver;
mod embedded;

use driver::{DriverError, MigrationConnection};

pub(crate) const HISTORY_TABLE: &str = "refinery_schema_history";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DatabaseKind {
    Metadata,
    Account,
}

pub(crate) fn metadata_runner() -> Runner {
    embedded::metadata::migrations::runner()
}

pub(crate) fn account_runner() -> Runner {
    embedded::account::migrations::runner()
}

pub(crate) fn migrate_metadata(
    connection: &mut Connection,
    database_path: &Path,
) -> Result<(), StorageError> {
    migrate_database(
        connection,
        database_path,
        metadata_runner(),
        DatabaseKind::Metadata,
    )
}

pub(crate) fn migrate_account(
    connection: &mut Connection,
    database_path: &Path,
) -> Result<(), StorageError> {
    migrate_database(
        connection,
        database_path,
        account_runner(),
        DatabaseKind::Account,
    )
}

fn migrate_database(
    connection: &mut Connection,
    database_path: &Path,
    runner: Runner,
    kind: DatabaseKind,
) -> Result<(), StorageError> {
    let migrations = runner.get_migrations().clone();
    let latest_version = migrations
        .iter()
        .map(|migration| i64::from(migration.version()))
        .max()
        .ok_or(StorageError::InvalidData)?;
    if table_exists(connection, HISTORY_TABLE)? {
        let applied = runner
            .get_applied_migrations(&mut MigrationConnection::new(connection))
            .map_err(|error| map_refinery_error(&error))?;
        let has_pending = migrations.iter().any(|migration| {
            !applied
                .iter()
                .any(|applied_migration| applied_migration.version() == migration.version())
        });
        if has_pending {
            snapshot_for_migration(connection, database_path, latest_version)?;
        }
        runner
            .run(&mut MigrationConnection::new(connection))
            .map_err(|error| map_refinery_error(&error))?;
        return Ok(());
    }

    let has_objects = database_has_objects(connection)?;
    let user_version = user_version(connection)?;
    if !has_objects && user_version == 0 {
        runner
            .run(&mut MigrationConnection::new(connection))
            .map_err(|error| map_refinery_error(&error))?;
        return Ok(());
    }

    let legacy_version = legacy_version(connection, user_version, kind)?;
    snapshot_for_migration(connection, database_path, latest_version)?;
    let target_version = i32::try_from(legacy_version).map_err(|_| StorageError::InvalidData)?;
    runner
        .set_target(Target::FakeVersion(target_version))
        .run(&mut MigrationConnection::new(connection))
        .map_err(|error| map_refinery_error(&error))?;
    Runner::new(&migrations)
        .run(&mut MigrationConnection::new(connection))
        .map_err(|error| map_refinery_error(&error))?;
    if legacy_uses_custom_history(kind, user_version) {
        connection
            .execute("DROP TABLE schema_migration", [])
            .map_err(|error| map_sqlite_error(&error))?;
    }
    Ok(())
}

fn legacy_version(
    connection: &Connection,
    user_version: i64,
    kind: DatabaseKind,
) -> Result<i64, StorageError> {
    match kind {
        DatabaseKind::Metadata if (1..=4).contains(&user_version) => Ok(user_version),
        DatabaseKind::Metadata
            if user_version == 5 && table_exists(connection, "schema_migration")? =>
        {
            Ok(4)
        }
        DatabaseKind::Account if user_version == 1 => Ok(1),
        DatabaseKind::Account
            if user_version == 2 && table_exists(connection, "schema_migration")? =>
        {
            Ok(1)
        }
        _ => Err(StorageError::InvalidData),
    }
}

fn legacy_uses_custom_history(kind: DatabaseKind, user_version: i64) -> bool {
    matches!(
        (kind, user_version),
        (DatabaseKind::Metadata, 5) | (DatabaseKind::Account, 2)
    )
}

fn user_version(connection: &Connection) -> Result<i64, StorageError> {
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

fn snapshot_for_migration(
    connection: &Connection,
    database_path: &Path,
    target_version: i64,
) -> Result<(), StorageError> {
    let snapshot = next_snapshot_path(database_path, target_version)?;
    snapshot_database(connection, &snapshot)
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

fn map_refinery_error(error: &RefineryError) -> StorageError {
    match error.kind() {
        Kind::DivergentVersion(..)
        | Kind::MissingVersion(..)
        | Kind::RepeatedVersion(..)
        | Kind::InvalidName
        | Kind::InvalidVersion
        | Kind::InvalidMigrationPath(..)
        | Kind::ConfigError(..)
        | Kind::InvalidMigrationFile(..) => StorageError::InvalidData,
        Kind::Connection(_, source) => match source.downcast_ref::<DriverError>() {
            Some(DriverError::Sqlite(error)) => map_sqlite_error(error),
            Some(DriverError::InvalidHistory) => StorageError::InvalidData,
            None => StorageError::Io,
        },
    }
}

#[cfg(test)]
mod tests;
