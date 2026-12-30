use std::fmt;

use refinery::Migration;
use refinery_core::traits::sync::{Migrate, Query, Transaction};
use rusqlite::Connection;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

const HISTORY_INSERT_PREFIX: &str =
    "INSERT INTO refinery_schema_history (version, name, applied_on, checksum) VALUES";

pub(super) struct MigrationConnection<'a> {
    connection: &'a mut Connection,
    pending_migration: Option<String>,
}

impl<'a> MigrationConnection<'a> {
    pub(super) fn new(connection: &'a mut Connection) -> Self {
        Self {
            connection,
            pending_migration: None,
        }
    }
}

#[derive(Debug)]
pub(super) enum DriverError {
    Sqlite(rusqlite::Error),
    InvalidHistory,
}

impl fmt::Display for DriverError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(error) => write!(formatter, "{error}"),
            Self::InvalidHistory => formatter.write_str("stored migration history is invalid"),
        }
    }
}

impl std::error::Error for DriverError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sqlite(error) => Some(error),
            Self::InvalidHistory => None,
        }
    }
}

impl From<rusqlite::Error> for DriverError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

impl Transaction for MigrationConnection<'_> {
    type Error = DriverError;

    fn execute<'a, T: Iterator<Item = &'a str>>(
        &mut self,
        queries: T,
    ) -> Result<usize, Self::Error> {
        let queries: Vec<&str> = queries.collect();
        match queries.as_slice() {
            [query] if query.starts_with(HISTORY_INSERT_PREFIX) => {
                if let Some(migration) = self.pending_migration.take() {
                    execute_queries(self.connection, &[migration.as_str(), query])?;
                } else {
                    execute_queries(self.connection, &[query])?;
                }
                Ok(1)
            }
            [query] => {
                if let Some(pending) = self.pending_migration.take() {
                    execute_queries(self.connection, &[pending.as_str()])?;
                }
                self.pending_migration = Some((*query).to_string());
                Ok(1)
            }
            many => {
                if let Some(migration) = self.pending_migration.take() {
                    let mut all = Vec::with_capacity(many.len() + 1);
                    all.push(migration.as_str());
                    all.extend_from_slice(many);
                    execute_queries(self.connection, &all)?;
                } else {
                    execute_queries(self.connection, many)?;
                }
                Ok(many.len())
            }
        }
    }
}

impl Query<Vec<Migration>> for MigrationConnection<'_> {
    fn query(&mut self, query: &str) -> Result<Vec<Migration>, Self::Error> {
        if let Some(migration) = self.pending_migration.take() {
            execute_queries(self.connection, &[migration.as_str()])?;
        }
        let transaction = self.connection.transaction()?;
        let applied = query_applied_migrations(&transaction, query)?;
        transaction.commit()?;
        Ok(applied)
    }
}

fn execute_queries(connection: &mut Connection, queries: &[&str]) -> Result<(), DriverError> {
    let transaction = connection.transaction()?;
    for query in queries {
        transaction.execute_batch(query)?;
    }
    transaction.commit()?;
    Ok(())
}

impl Migrate for MigrationConnection<'_> {}

fn query_applied_migrations(
    connection: &Connection,
    query: &str,
) -> Result<Vec<Migration>, DriverError> {
    let mut statement = connection.prepare(query)?;
    let mut rows = statement.query([])?;
    let mut applied = Vec::new();
    while let Some(row) = rows.next()? {
        let version: refinery::SchemaVersion = row.get(0)?;
        let name: String = row.get(1)?;
        let applied_on: String = row.get(2)?;
        let applied_on = OffsetDateTime::parse(&applied_on, &Rfc3339)
            .map_err(|_| DriverError::InvalidHistory)?;
        let checksum: String = row.get(3)?;
        let checksum = checksum
            .parse::<u64>()
            .map_err(|_| DriverError::InvalidHistory)?;
        applied.push(Migration::applied(version, name, applied_on, checksum));
    }
    Ok(applied)
}
