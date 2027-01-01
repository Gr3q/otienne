use super::*;
use refinery::Migration;
use rusqlite::Connection;
use std::fs;
use std::path::Path;
use tempfile::tempdir;
fn history_rows(connection: &Connection) -> Vec<(i32, String, String, String)> {
    let mut statement = connection
        .prepare(
            "SELECT version, name, applied_on, checksum
             FROM refinery_schema_history
             ORDER BY version",
        )
        .expect("history statement");
    statement
        .query_map([], |row| {
            Ok((
                row.get::<_, i32>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })
        .expect("history rows")
        .collect::<Result<_, _>>()
        .expect("history data")
}
fn assert_history_matches(connection: &Connection, runner: &Runner) {
    let rows = history_rows(connection);
    let migrations = runner.get_migrations();
    assert_eq!(rows.len(), migrations.len());
    for (row, migration) in rows.iter().zip(migrations) {
        assert_eq!(row.0, migration.version());
        assert_eq!(row.1, migration.name());
        assert_ne!(row.2.len(), 0);
        assert_eq!(row.3, migration.checksum().to_string());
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
fn table_exists(connection: &Connection, table: &str) -> bool {
    let count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            params![table],
            |row| row.get(0),
        )
        .expect("table count");
    count > 0
}
fn metadata_with_pending_v2() -> (tempfile::TempDir, Connection, Vec<Migration>) {
    let root = tempdir().expect("temporary directory");
    let path = root.path().join("metadata.db");
    let mut connection = Connection::open(&path).expect("metadata");
    let first = metadata_runner().get_migrations()[0].clone();
    let second = Migration::unapplied("V2__future", "CREATE TABLE future_table (id INTEGER);")
        .expect("future migration");
    migrate_database(
        &mut connection,
        &path,
        &Runner::new(std::slice::from_ref(&first)),
    )
    .expect("initial migrate");
    (root, connection, vec![first, second])
}

mod history;
mod snapshots;
