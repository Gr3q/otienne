use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use crate::storage::migrations::migrate_metadata;
use crate::storage::sqlite::{METADATA_FILE, map_sqlite_error, open_connection};
use crate::storage::{PendingSecretCleanup, StorageError};
use crate::{AccountRef, SavedAccount};

pub(super) fn open(root: &Path) -> Result<Connection, StorageError> {
    let path = root.join(METADATA_FILE);
    let mut connection = open_connection(&path)?;
    migrate_metadata(&mut connection, &path)?;
    Ok(connection)
}

struct AccountRow {
    connection_id: String,
    user_id: String,
    service_id: String,
    backend_kind: String,
    display_address: String,
    identity_json: String,
    has_stored_access: i64,
}

impl AccountRow {
    fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            connection_id: row.get(0)?,
            user_id: row.get(1)?,
            service_id: row.get(2)?,
            backend_kind: row.get(3)?,
            display_address: row.get(4)?,
            identity_json: row.get(5)?,
            has_stored_access: row.get(6)?,
        })
    }

    fn into_saved_account(self) -> Result<SavedAccount, StorageError> {
        let identity =
            serde_json::from_str(&self.identity_json).map_err(|_| StorageError::InvalidData)?;
        Ok(SavedAccount {
            account: AccountRef {
                connection_id: crate::ConnectionId(self.connection_id),
                user_id: self.user_id,
            },
            service_id: self.service_id,
            backend_kind: self.backend_kind,
            display_address: self.display_address,
            identity,
            has_stored_access: self.has_stored_access != 0,
        })
    }
}

pub(super) fn load_accounts(connection: &Connection) -> Result<Vec<SavedAccount>, StorageError> {
    let mut statement = connection
        .prepare(
            "SELECT connection_id, user_id, service_id, backend_kind,
                    display_address, identity_json, has_stored_access
             FROM accounts
             ORDER BY created_at, local_id",
        )
        .map_err(|error| map_sqlite_error(&error))?;
    let rows = statement
        .query_map([], AccountRow::from_row)
        .map_err(|error| map_sqlite_error(&error))?;
    let mut accounts = Vec::new();
    for row in rows {
        accounts.push(
            row.map_err(|error| map_sqlite_error(&error))?
                .into_saved_account()?,
        );
    }
    Ok(accounts)
}

pub(super) fn save_accounts(
    connection: &mut Connection,
    accounts: &[SavedAccount],
) -> Result<(), StorageError> {
    let transaction = connection
        .transaction()
        .map_err(|error| map_sqlite_error(&error))?;
    let mut existing = {
        let mut statement = transaction
            .prepare_cached("SELECT connection_id, user_id, local_id FROM accounts")
            .map_err(|error| map_sqlite_error(&error))?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    (row.get::<_, String>(0)?, row.get::<_, String>(1)?),
                    row.get::<_, String>(2)?,
                ))
            })
            .map_err(|error| map_sqlite_error(&error))?;
        rows.collect::<Result<HashMap<_, _>, _>>()
            .map_err(|error| map_sqlite_error(&error))?
    };
    transaction
        .execute("DELETE FROM accounts", [])
        .map_err(|error| map_sqlite_error(&error))?;
    for account in accounts {
        let key = (
            account.account.connection_id.0.clone(),
            account.account.user_id.clone(),
        );
        let local_id = existing
            .remove(&key)
            .unwrap_or_else(|| Uuid::now_v7().to_string());
        let identity_json =
            serde_json::to_string(&account.identity).map_err(|_| StorageError::InvalidData)?;
        transaction
            .execute(
                "INSERT INTO accounts (
                    connection_id, user_id, local_id, service_id, backend_kind,
                    display_address, identity_json, created_at, has_stored_access
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    account.account.connection_id.0,
                    account.account.user_id,
                    local_id,
                    account.service_id,
                    account.backend_kind,
                    account.display_address,
                    identity_json,
                    now_nanos(),
                    i64::from(account.has_stored_access),
                ],
            )
            .map_err(|error| map_sqlite_error(&error))?;
    }
    transaction
        .commit()
        .map_err(|error| map_sqlite_error(&error))
}

pub(super) fn load_active_account(
    connection: &Connection,
) -> Result<Option<AccountRef>, StorageError> {
    connection
        .query_row(
            "SELECT connection_id, user_id FROM active_account LIMIT 1",
            [],
            |row| {
                Ok(AccountRef {
                    connection_id: crate::ConnectionId(row.get(0)?),
                    user_id: row.get(1)?,
                })
            },
        )
        .optional()
        .map_err(|error| map_sqlite_error(&error))
}

pub(super) fn save_active_account(
    connection: &mut Connection,
    account: Option<&AccountRef>,
) -> Result<(), StorageError> {
    let transaction = connection
        .transaction()
        .map_err(|error| map_sqlite_error(&error))?;
    transaction
        .execute("DELETE FROM active_account", [])
        .map_err(|error| map_sqlite_error(&error))?;
    if let Some(account) = account {
        transaction
            .execute(
                "INSERT INTO active_account (connection_id, user_id) VALUES (?1, ?2)",
                params![account.connection_id.0, account.user_id],
            )
            .map_err(|error| map_sqlite_error(&error))?;
    }
    transaction
        .commit()
        .map_err(|error| map_sqlite_error(&error))
}

pub(super) fn load_pending_secret_cleanups(
    connection: &Connection,
) -> Result<Vec<PendingSecretCleanup>, StorageError> {
    let mut statement = connection
        .prepare(
            "SELECT connection_id, user_id, backend_kind
             FROM pending_secret_cleanup
             ORDER BY connection_id, user_id",
        )
        .map_err(|error| map_sqlite_error(&error))?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .map_err(|error| map_sqlite_error(&error))?;
    let mut cleanups = Vec::new();
    for row in rows {
        let (connection_id, user_id, backend_kind) =
            row.map_err(|error| map_sqlite_error(&error))?;
        cleanups.push(PendingSecretCleanup {
            account: AccountRef {
                connection_id: crate::ConnectionId(connection_id),
                user_id,
            },
            backend_kind,
        });
    }
    Ok(cleanups)
}

pub(super) fn save_pending_secret_cleanup(
    connection: &Connection,
    cleanup: &PendingSecretCleanup,
) -> Result<(), StorageError> {
    connection
        .execute(
            "INSERT INTO pending_secret_cleanup (connection_id, user_id, backend_kind)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(connection_id, user_id) DO UPDATE SET backend_kind = excluded.backend_kind",
            params![
                cleanup.account.connection_id.0,
                cleanup.account.user_id,
                cleanup.backend_kind,
            ],
        )
        .map_err(|error| map_sqlite_error(&error))?;
    Ok(())
}

pub(super) fn delete_pending_secret_cleanup(
    connection: &Connection,
    account: &AccountRef,
) -> Result<(), StorageError> {
    connection
        .execute(
            "DELETE FROM pending_secret_cleanup
             WHERE connection_id = ?1 AND user_id = ?2",
            params![account.connection_id.0, account.user_id],
        )
        .map_err(|error| map_sqlite_error(&error))?;
    Ok(())
}

pub(super) fn scrub_snapshots(root: &Path, account: &AccountRef) -> Result<(), StorageError> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(_) => return Err(StorageError::Io),
    };
    for entry in entries {
        let entry = entry.map_err(|_| StorageError::Io)?;
        let file_name = entry.file_name();
        let Some(file_name) = file_name.to_str() else {
            continue;
        };
        if !file_name.starts_with("metadata.db.pre-v")
            || !Path::new(file_name)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("bak"))
        {
            continue;
        }
        if !entry.file_type().map_err(|_| StorageError::Io)?.is_file() {
            continue;
        }
        let path = entry.path();
        if scrub_snapshot(&path, account).is_err() {
            match fs::remove_file(&path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Err(StorageError::Io),
            }
        }
    }
    Ok(())
}

fn scrub_snapshot(path: &Path, account: &AccountRef) -> Result<(), StorageError> {
    let connection = Connection::open(path).map_err(|error| map_sqlite_error(&error))?;
    connection
        .execute_batch("PRAGMA secure_delete = ON;")
        .map_err(|error| map_sqlite_error(&error))?;
    let mut removed = false;
    for table in ["accounts", "active_account", "pending_secret_cleanup"] {
        if snapshot_table_exists(&connection, table)? {
            let count = connection
                .execute(
                    &format!(
                        "DELETE FROM {table}
                         WHERE connection_id = ?1 AND user_id = ?2"
                    ),
                    params![account.connection_id.0, account.user_id],
                )
                .map_err(|error| map_sqlite_error(&error))?;
            removed |= count > 0;
        }
    }
    if removed {
        connection
            .execute_batch("VACUUM;")
            .map_err(|error| map_sqlite_error(&error))?;
    }
    Ok(())
}

fn snapshot_table_exists(connection: &Connection, table: &str) -> Result<bool, StorageError> {
    let count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            params![table],
            |row| row.get(0),
        )
        .map_err(|error| map_sqlite_error(&error))?;
    Ok(count > 0)
}

pub(super) fn find_local_id(
    connection: &Connection,
    account: &AccountRef,
) -> Result<Option<String>, StorageError> {
    connection
        .query_row(
            "SELECT local_id FROM accounts
             WHERE connection_id = ?1 AND user_id = ?2",
            params![account.connection_id.0, account.user_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|error| map_sqlite_error(&error))
}

pub(super) fn require_local_id(
    connection: &Connection,
    account: &AccountRef,
) -> Result<String, StorageError> {
    find_local_id(connection, account)?.ok_or(StorageError::InvalidData)
}

fn now_nanos() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| {
            i64::try_from(duration.as_nanos()).unwrap_or(i64::MAX)
        })
}

#[cfg(test)]
mod tests;
