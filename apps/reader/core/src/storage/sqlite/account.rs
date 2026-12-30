use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, params};

use crate::storage::migrations::{ACCOUNT_MIGRATIONS, migrate};
use crate::storage::sqlite::{map_sqlite_error, open_connection};
use crate::storage::{StorageError, UserPreferences};

pub(super) fn database_path(root: &Path, local_id: &str) -> PathBuf {
    root.join("accounts").join(format!("{local_id}.db"))
}

pub(super) fn open(root: &Path, local_id: &str) -> Result<Connection, StorageError> {
    let path = database_path(root, local_id);
    let mut connection = open_connection(&path)?;
    migrate(&mut connection, &path, &ACCOUNT_MIGRATIONS)?;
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
mod tests {
    use std::collections::BTreeMap;
    use std::fs;

    use super::*;
    use crate::storage::migrations::ACCOUNT_MIGRATIONS;
    use crate::storage::sqlite::{METADATA_FILE, SqliteAppStorage};
    use crate::storage::test_support::{account, saved_account, temporary_directory};
    use crate::storage::{AppStorage, UserPreferences};

    #[test]
    fn sqlite_storage_migrates_legacy_account_database_with_history_and_snapshot() {
        let root = temporary_directory();
        let storage = SqliteAppStorage::new(root.clone());
        storage
            .save_accounts(&[saved_account("maya")])
            .expect("save account");
        let metadata = Connection::open(root.join(METADATA_FILE)).expect("metadata");
        let local_id: String = metadata
            .query_row(
                "SELECT local_id FROM accounts WHERE user_id = 'maya'",
                [],
                |row| row.get(0),
            )
            .expect("local id");
        drop(metadata);

        let account_path = database_path(&root, &local_id);
        fs::create_dir_all(account_path.parent().expect("accounts directory"))
            .expect("create accounts");
        let legacy = Connection::open(&account_path).expect("legacy account");
        legacy
            .execute_batch(
                "CREATE TABLE preferences (
                    key TEXT PRIMARY KEY,
                    value_json TEXT NOT NULL
                ) STRICT;
                INSERT INTO preferences (key, value_json) VALUES ('show_read.feed', 'true');
                PRAGMA user_version = 1;",
            )
            .expect("legacy account schema");
        drop(legacy);

        let preferences = storage
            .load_preferences(&account("maya"))
            .expect("migrated preferences");
        assert_eq!(
            preferences,
            UserPreferences {
                values: BTreeMap::from([("show_read.feed".to_string(), serde_json::json!(true))])
            }
        );

        let migrated = Connection::open(&account_path).expect("migrated account");
        let version: i64 = migrated
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .expect("account version");
        assert_eq!(version, ACCOUNT_MIGRATIONS.latest_version());
        let history_count: i64 = migrated
            .query_row("SELECT COUNT(*) FROM schema_migration", [], |row| {
                row.get(0)
            })
            .expect("account history");
        assert_eq!(history_count, ACCOUNT_MIGRATIONS.latest_version());
        drop(migrated);

        let snapshot_path = root
            .join("accounts")
            .join(format!("{local_id}.db.pre-v2.bak"));
        assert!(snapshot_path.exists());
        let snapshot = Connection::open(&snapshot_path).expect("account snapshot");
        let snapshot_version: i64 = snapshot
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .expect("snapshot version");
        assert_eq!(snapshot_version, 1);
        drop(snapshot);

        storage
            .delete_user_data(&account("maya"))
            .expect("delete user data");
        assert!(!account_path.exists());
        assert!(!snapshot_path.exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn sqlite_storage_fresh_account_database_has_no_snapshot() {
        let root = temporary_directory();
        let storage = SqliteAppStorage::new(root.clone());
        storage
            .save_accounts(&[saved_account("maya")])
            .expect("save account");
        storage
            .set_preference(&account("maya"), "show_read.feed", &serde_json::json!(true))
            .expect("set preference");
        let has_snapshot = fs::read_dir(root.join("accounts"))
            .expect("accounts directory")
            .flatten()
            .any(|entry| entry.file_name().to_string_lossy().contains(".pre-v"));
        assert!(!has_snapshot);
        let _ = fs::remove_dir_all(root);
    }
}
