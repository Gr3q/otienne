use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, params};

use crate::storage::migrations::migrate_account;
use crate::storage::sqlite::{map_sqlite_error, open_connection};
use crate::storage::{StorageError, UserPreferences};
use crate::{FeedSnapshot, SourceFetchState};

pub(super) fn database_path(root: &Path, local_id: &str) -> PathBuf {
    root.join("accounts").join(format!("{local_id}.db"))
}

pub(super) fn open(root: &Path, local_id: &str) -> Result<Connection, StorageError> {
    let path = database_path(root, local_id);
    let mut connection = open_connection(&path)?;
    migrate_account(&mut connection, &path)?;
    Ok(connection)
}

pub(super) fn load_preferences(connection: &Connection) -> Result<UserPreferences, StorageError> {
    let mut statement = connection
        .prepare("SELECT key, value_json FROM preferences")
        .map_err(|error| map_sqlite_error(&error))?;
    let rows = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(|error| map_sqlite_error(&error))?;
    let mut preferences = UserPreferences::default();
    for row in rows {
        let (key, value_json) = row.map_err(|error| map_sqlite_error(&error))?;
        let value = serde_json::from_str(&value_json).map_err(|_| StorageError::InvalidData)?;
        preferences.values.insert(key, value);
    }
    Ok(preferences)
}

pub(super) fn save_preference(
    connection: &Connection,
    key: &str,
    value: &serde_json::Value,
) -> Result<(), StorageError> {
    let value_json = serde_json::to_string(value).map_err(|_| StorageError::InvalidData)?;
    connection
        .execute(
            "INSERT INTO preferences (key, value_json) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
            params![key, value_json],
        )
        .map_err(|error| map_sqlite_error(&error))?;
    Ok(())
}

pub(super) fn load_feed_snapshot(
    connection: &Connection,
) -> Result<Option<FeedSnapshot>, StorageError> {
    let snapshot_json = connection
        .query_row(
            "SELECT snapshot_json FROM feed_snapshot WHERE id = 1",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(|error| map_sqlite_error(&error))?;
    snapshot_json
        .map(|json| serde_json::from_str(&json).map_err(|_| StorageError::InvalidData))
        .transpose()
}

pub(super) fn save_feed_snapshot(
    connection: &Connection,
    snapshot: &FeedSnapshot,
) -> Result<(), StorageError> {
    let snapshot_json = serde_json::to_string(snapshot).map_err(|_| StorageError::InvalidData)?;
    connection
        .execute(
            "INSERT INTO feed_snapshot (id, snapshot_json) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET snapshot_json = excluded.snapshot_json",
            params![snapshot_json],
        )
        .map_err(|error| map_sqlite_error(&error))?;
    Ok(())
}

pub(super) fn load_adapter_state(
    connection: &Connection,
    key: &str,
) -> Result<Option<serde_json::Value>, StorageError> {
    let value_json = connection
        .query_row(
            "SELECT value_json FROM adapter_state WHERE key = ?1",
            params![key],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(|error| map_sqlite_error(&error))?;
    value_json
        .map(|json| serde_json::from_str(&json).map_err(|_| StorageError::InvalidData))
        .transpose()
}

pub(super) fn save_adapter_state(
    connection: &Connection,
    key: &str,
    value: &serde_json::Value,
) -> Result<(), StorageError> {
    let value_json = serde_json::to_string(value).map_err(|_| StorageError::InvalidData)?;
    connection
        .execute(
            "INSERT INTO adapter_state (key, value_json) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
            params![key, value_json],
        )
        .map_err(|error| map_sqlite_error(&error))?;
    Ok(())
}

pub(super) fn load_source_fetch_states(
    connection: &Connection,
) -> Result<HashMap<String, SourceFetchState>, StorageError> {
    let states_json = connection
        .query_row(
            "SELECT states_json FROM source_fetch_state WHERE id = 1",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(|error| map_sqlite_error(&error))?;
    states_json
        .map(|json| serde_json::from_str(&json).map_err(|_| StorageError::InvalidData))
        .transpose()
        .map(Option::unwrap_or_default)
}

pub(super) fn save_source_fetch_states(
    connection: &Connection,
    states: &HashMap<String, SourceFetchState>,
) -> Result<(), StorageError> {
    let states_json = serde_json::to_string(states).map_err(|_| StorageError::InvalidData)?;
    connection
        .execute(
            "INSERT INTO source_fetch_state (id, states_json) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET states_json = excluded.states_json",
            params![states_json],
        )
        .map_err(|error| map_sqlite_error(&error))?;
    Ok(())
}

pub(super) fn delete_database(root: &Path, local_id: &str) -> Result<(), StorageError> {
    let database_path = database_path(root, local_id);
    for path in [
        database_path.clone(),
        PathBuf::from(format!("{}-wal", database_path.display())),
        PathBuf::from(format!("{}-shm", database_path.display())),
    ] {
        match fs::remove_file(path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(StorageError::Io),
        }
    }
    remove_snapshots(root, local_id)
}

fn remove_snapshots(root: &Path, local_id: &str) -> Result<(), StorageError> {
    let directory = root.join("accounts");
    let entries = match fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(_) => return Err(StorageError::Io),
    };
    let prefix = format!("{local_id}.db.pre-v");
    for entry in entries {
        let entry = entry.map_err(|_| StorageError::Io)?;
        let file_name = entry.file_name();
        let Some(file_name) = file_name.to_str() else {
            continue;
        };
        if file_name.starts_with(&prefix)
            && Path::new(file_name)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("bak"))
        {
            match fs::remove_file(entry.path()) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Err(StorageError::Io),
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
