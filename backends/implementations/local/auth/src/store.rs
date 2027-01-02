use std::fs;
use std::path::{Path, PathBuf};

use calmcolumn_reader_core::storage::{migrate_database, open_sqlite_connection};
use calmcolumn_reader_core::{AuthError, AuthErrorCategory};
use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

mod embedded {
    refinery::embed_migrations!("migrations");
}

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

    pub fn start_session(
        &self,
        username: &str,
        session_ref: &str,
    ) -> Result<StoredSession, AuthError> {
        let mut connection = self.open()?;
        let transaction = connection.transaction().map_err(|_| invalid_store())?;
        let existing = transaction
            .query_row(
                "SELECT user_id FROM local_users WHERE username = ?1",
                params![username],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(|_| invalid_store())?;
        let user_id = if let Some(user_id) = existing {
            user_id
        } else {
            let user_id = Uuid::now_v7().to_string();
            transaction
                .execute(
                    "INSERT INTO local_users (user_id, username) VALUES (?1, ?2)",
                    params![user_id, username],
                )
                .map_err(|_| invalid_store())?;
            user_id
        };
        transaction
            .execute(
                "INSERT INTO local_sessions (user_id, session_ref)
                 VALUES (?1, ?2)
                 ON CONFLICT(user_id) DO UPDATE SET session_ref = excluded.session_ref",
                params![user_id, session_ref],
            )
            .map_err(|_| invalid_store())?;
        transaction.commit().map_err(|_| invalid_store())?;
        Ok(StoredSession {
            user_id,
            username: username.to_string(),
            session_ref: session_ref.to_string(),
        })
    }

    pub fn find_session(&self, user_id: &str) -> Result<Option<StoredSession>, AuthError> {
        let connection = self.open()?;
        connection
            .query_row(
                "SELECT users.user_id, users.username, sessions.session_ref
                 FROM local_users AS users
                 JOIN local_sessions AS sessions ON sessions.user_id = users.user_id
                 WHERE users.user_id = ?1",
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

    pub fn delete_session(&self, user_id: &str) -> Result<(), AuthError> {
        let connection = self.open()?;
        connection
            .execute(
                "DELETE FROM local_sessions WHERE user_id = ?1",
                params![user_id],
            )
            .map_err(|_| invalid_store())?;
        Ok(())
    }

    pub fn remove_user(&self, user_id: &str) -> Result<(), AuthError> {
        let mut connection = self.open()?;
        connection
            .execute_batch("PRAGMA secure_delete = ON;")
            .map_err(|_| invalid_store())?;
        let transaction = connection.transaction().map_err(|_| invalid_store())?;
        transaction
            .execute(
                "DELETE FROM local_sessions WHERE user_id = ?1",
                params![user_id],
            )
            .map_err(|_| invalid_store())?;
        transaction
            .execute(
                "DELETE FROM local_users WHERE user_id = ?1",
                params![user_id],
            )
            .map_err(|_| invalid_store())?;
        transaction.commit().map_err(|_| invalid_store())?;
        scrub_snapshots(&self.path, user_id)
    }

    fn open(&self) -> Result<Connection, AuthError> {
        open_and_migrate(&self.path)
    }
}

fn open_and_migrate(path: &Path) -> Result<Connection, AuthError> {
    let mut connection = open_sqlite_connection(path).map_err(AuthError::from)?;
    migrate_database(&mut connection, path, &embedded::migrations::runner())
        .map_err(AuthError::from)?;
    Ok(connection)
}
fn scrub_snapshots(database_path: &Path, user_id: &str) -> Result<(), AuthError> {
    let Some(file_name) = database_path.file_name().and_then(|name| name.to_str()) else {
        return Err(invalid_store());
    };
    let Some(directory) = database_path.parent() else {
        return Err(invalid_store());
    };
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(_) => return Err(invalid_store()),
    };
    let prefix = format!("{file_name}.pre-v");
    for entry in entries {
        let entry = entry.map_err(|_| invalid_store())?;
        let file_name = entry.file_name();
        let Some(file_name) = file_name.to_str() else {
            continue;
        };
        if !file_name.starts_with(&prefix)
            || !Path::new(file_name)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("bak"))
        {
            continue;
        }
        if !entry.file_type().map_err(|_| invalid_store())?.is_file() {
            continue;
        }
        let path = entry.path();
        if scrub_snapshot(&path, user_id).is_err() {
            match fs::remove_file(&path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Err(invalid_store()),
            }
        }
    }
    Ok(())
}

fn scrub_snapshot(path: &Path, user_id: &str) -> Result<(), AuthError> {
    let connection = Connection::open(path).map_err(|_| invalid_store())?;
    connection
        .execute_batch("PRAGMA secure_delete = ON;")
        .map_err(|_| invalid_store())?;
    let mut removed = false;
    for table in ["local_sessions", "local_users"] {
        if !snapshot_table_exists(&connection, table)? {
            continue;
        }
        let count = connection
            .execute(
                &format!("DELETE FROM {table} WHERE user_id = ?1"),
                params![user_id],
            )
            .map_err(|_| invalid_store())?;
        removed |= count > 0;
    }
    if removed {
        connection
            .execute_batch("VACUUM;")
            .map_err(|_| invalid_store())?;
    }
    Ok(())
}

fn snapshot_table_exists(connection: &Connection, table: &str) -> Result<bool, AuthError> {
    let count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            params![table],
            |row| row.get(0),
        )
        .map_err(|_| invalid_store())?;
    Ok(count > 0)
}

fn invalid_store() -> AuthError {
    AuthError::new(AuthErrorCategory::Internal)
}

#[cfg(test)]
mod tests;
