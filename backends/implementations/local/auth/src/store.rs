use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use otium_reader_core::{AuthError, AuthErrorCategory};
use rusqlite::{Connection, OptionalExtension, params};

const SCHEMA_VERSION: i64 = 1;
const MIGRATION_V1: &str = include_str!("../migrations/V1__sessions.sql");

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct StoredSession {
    pub user_id: String,
    pub username: String,
    pub session_ref: String,
}

pub(super) struct SessionStore {
    path: PathBuf,
}

impl SessionStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn save(&self, session: &StoredSession) -> Result<(), AuthError> {
        let connection = self.open()?;
        connection
            .execute(
                "INSERT INTO local_sessions (user_id, username, session_ref)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(user_id) DO UPDATE SET
                    username = excluded.username,
                    session_ref = excluded.session_ref",
                params![session.user_id, session.username, session.session_ref],
            )
            .map_err(|_| invalid_store())?;
        Ok(())
    }

    pub fn find_by_user(&self, user_id: &str) -> Result<Option<StoredSession>, AuthError> {
        let connection = self.open()?;
        connection
            .query_row(
                "SELECT user_id, username, session_ref
                 FROM local_sessions
                 WHERE user_id = ?1",
                params![user_id],
                |row| {
                    Ok(StoredSession {
                        user_id: row.get(0)?,
                        username: row.get(1)?,
                        session_ref: row.get(2)?,
                    })
                },
            )
            .optional()
            .map_err(|_| invalid_store())
    }

    pub fn delete_user(&self, user_id: &str) -> Result<(), AuthError> {
        let connection = self.open()?;
        connection
            .execute(
                "DELETE FROM local_sessions WHERE user_id = ?1",
                params![user_id],
            )
            .map_err(|_| invalid_store())?;
        Ok(())
    }

    fn open(&self) -> Result<Connection, AuthError> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|_| invalid_store())?;
        }
        let mut connection = open_connection(&self.path)?;
        migrate(&mut connection)?;
        Ok(connection)
    }
}

fn open_connection(path: &Path) -> Result<Connection, AuthError> {
    let connection = Connection::open(path).map_err(|_| invalid_store())?;
    connection
        .busy_timeout(Duration::from_secs(5))
        .map_err(|_| invalid_store())?;
    connection
        .execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;",
        )
        .map_err(|_| invalid_store())?;
    Ok(connection)
}

fn migrate(connection: &mut Connection) -> Result<(), AuthError> {
    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|_| invalid_store())?;
    match version {
        0 => {
            let transaction = connection.transaction().map_err(|_| invalid_store())?;
            transaction
                .execute_batch(MIGRATION_V1)
                .map_err(|_| invalid_store())?;
            transaction
                .pragma_update(None, "user_version", SCHEMA_VERSION)
                .map_err(|_| invalid_store())?;
            transaction.commit().map_err(|_| invalid_store())?;
            Ok(())
        }
        SCHEMA_VERSION => Ok(()),
        _ => Err(invalid_store()),
    }
}

fn invalid_store() -> AuthError {
    AuthError::new(AuthErrorCategory::Internal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn sessions_persist_and_are_removed_per_user() {
        let directory = tempdir().expect("temporary directory");
        let path = directory.path().join("local").join("auth.db");
        let store = SessionStore::new(path.clone());
        let first = StoredSession {
            session_ref: "session-1".to_string(),
            user_id: "maya".to_string(),
            username: "Maya".to_string(),
        };
        let second = StoredSession {
            session_ref: "session-2".to_string(),
            user_id: "sam".to_string(),
            username: "Sam".to_string(),
        };
        store.save(&first).expect("save first");
        store.save(&second).expect("save second");

        let reopened = SessionStore::new(path);
        assert_eq!(
            reopened.find_by_user("maya").expect("find"),
            Some(first.clone())
        );
        assert_eq!(
            reopened.find_by_user("sam").expect("find"),
            Some(second.clone())
        );

        reopened.delete_user("maya").expect("delete");
        assert_eq!(reopened.find_by_user("maya").expect("find"), None);
        assert_eq!(reopened.find_by_user("sam").expect("find"), Some(second));
    }

    #[test]
    fn unknown_schema_version_is_rejected() {
        let directory = tempdir().expect("temporary directory");
        let path = directory.path().join("auth.db");
        let connection = Connection::open(&path).expect("create database");
        connection
            .execute_batch("PRAGMA user_version = 99;")
            .expect("set version");
        drop(connection);

        let store = SessionStore::new(path);
        let error = store.find_by_user("maya").expect_err("future schema");
        assert_eq!(error.category, AuthErrorCategory::Internal);
    }
}
