use std::{fs, path::Path};

use rusqlite::{
    Connection, ErrorCode, OpenFlags, TransactionBehavior,
    backup::{Backup, StepResult},
};

use crate::{
    key::Key,
    open::{OpenError, connect, open_checked, remove_leftovers, sqlite_error, with_suffix},
};

pub const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/0001_initial.sql"),
    include_str!("../migrations/0002_movement_indexes.sql"),
];

pub fn run(
    database: &mut Connection,
    path: &Path,
    key: &Key,
    migrations: &[&str],
) -> Result<(), OpenError> {
    // SQLite changes a rule of a table by replacing the table, which breaks its references for a
    // moment. This setting does nothing inside a transaction.
    set_foreign_keys(database, false)?;
    migrate(database, path, key, migrations)?;
    set_foreign_keys(database, true)
}

fn set_foreign_keys(database: &Connection, on: bool) -> Result<(), OpenError> {
    database
        .pragma_update(None, "foreign_keys", on)
        .map_err(|error| sqlite_error(&error))
}

fn migrate(
    database: &mut Connection,
    path: &Path,
    key: &Key,
    migrations: &[&str],
) -> Result<(), OpenError> {
    let change = database
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|error| sqlite_error(&error))?;
    let version = version(&change)?;
    let missing = migrations.get(version..).ok_or(OpenError::NewerVersion)?;
    if missing.is_empty() {
        return Ok(());
    }
    if version > 0 {
        back_up(path, key, version)?;
    }
    apply(&change, missing, migrations.len()).map_err(|error| sqlite_error(&error))?;
    let broken: bool = change
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM pragma_foreign_key_check)",
            [],
            |row| row.get(0),
        )
        .map_err(|error| sqlite_error(&error))?;
    if broken {
        return Err(OpenError::Database(ErrorCode::ConstraintViolation));
    }
    change.commit().map_err(|error| sqlite_error(&error))
}

fn version(database: &Connection) -> Result<usize, OpenError> {
    let version: i64 = database
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|error| sqlite_error(&error))?;
    usize::try_from(version).map_err(|_| OpenError::NewerVersion)
}

fn apply(change: &Connection, missing: &[&str], version: usize) -> rusqlite::Result<()> {
    for migration in missing {
        change.execute_batch(migration)?;
    }
    change.execute_batch(&format!("PRAGMA user_version = {version}"))
}

fn back_up(path: &Path, key: &Key, version: usize) -> Result<(), OpenError> {
    let copy = with_suffix(path, &format!(".v{version}"));
    let new = with_suffix(&copy, ".new");
    remove_leftovers(&new)?;

    let source = connect(path, key, OpenFlags::empty())?;
    let mut target = connect(&new, key, OpenFlags::SQLITE_OPEN_CREATE)?;
    let end = Backup::new(&source, &mut target)
        .and_then(|backup| backup.step(-1))
        .map_err(|error| sqlite_error(&error))?;
    if end != StepResult::Done {
        return Err(OpenError::Database(ErrorCode::DatabaseBusy));
    }
    target.close().map_err(|(_, error)| sqlite_error(&error))?;

    let healthy: String = open_checked(&new, key)?
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(|error| sqlite_error(&error))?;
    if healthy != "ok" {
        return Err(OpenError::Damaged);
    }
    // SQLite would mix the journal of an older copy into this one.
    remove_leftovers(&copy)?;
    fs::rename(&new, &copy)?;
    Ok(())
}
