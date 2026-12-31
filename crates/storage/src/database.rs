use std::ops::Deref;

use rusqlite::{Connection, Transaction, TransactionBehavior};

use crate::{
    copy::copy_pages,
    open::{OpenError, sqlite_error},
};

pub struct Database {
    pub(crate) connection: Connection,
}

/// A change that is being written. It reads its own writes.
pub struct Change<'a> {
    transaction: Transaction<'a>,
    now: String,
}

impl Change<'_> {
    /// The one moment of the whole change, for `created_at`, `updated_at` and `deleted_at`.
    pub fn now(&self) -> &str {
        &self.now
    }
}

impl Deref for Change<'_> {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        &self.transaction
    }
}

impl Database {
    pub(crate) fn new(connection: Connection) -> rusqlite::Result<Self> {
        record_undo_steps(&connection)?;
        Ok(Self { connection })
    }

    /// Runs queries. SQLite refuses to write rows here, as long as they do not change a `PRAGMA`.
    pub fn read<T, E: From<rusqlite::Error>>(
        &self,
        queries: impl FnOnce(&Connection) -> Result<T, E>,
    ) -> Result<T, E> {
        self.connection.pragma_update(None, "query_only", true)?;
        queries(&self.connection)
    }

    /// Saves everything `change` writes, or nothing if it returns an error.
    ///
    /// Everything inside is undone together. Rows are never removed: set `deleted_at`.
    /// `change` only writes rows: no `COMMIT`, `PRAGMA` or changes of tables.
    pub fn write<T, E: From<rusqlite::Error>>(
        &mut self,
        change: impl FnOnce(&Change) -> Result<T, E>,
    ) -> Result<T, E> {
        self.transact(|open| {
            let previous: i64 =
                open.query_row("SELECT coalesce(max(id), 0) FROM undo_step", [], |row| {
                    row.get(0)
                })?;
            let result = change(open)?;
            open.execute(
                "DELETE FROM undo_step
                WHERE id <= ?1 AND EXISTS (SELECT 1 FROM undo_step WHERE id > ?1)",
                [previous],
            )?;
            Ok(result)
        })
    }

    /// Takes back the last change since the app opened. Returns whether there was one.
    ///
    /// The rows it touches get a new `updated_at`, and the ones it had added get a `deleted_at`.
    pub fn undo(&mut self) -> rusqlite::Result<bool> {
        self.transact(|open| {
            let steps: Vec<String> = open
                .prepare("SELECT sql FROM undo_step ORDER BY id DESC")?
                .query_map([], |row| row.get(0))?
                .collect::<Result<_, _>>()?;
            for step in &steps {
                open.execute(step, [open.now()])?;
            }
            open.execute("DELETE FROM undo_step", [])?;
            Ok(!steps.is_empty())
        })
    }

    /// Replaces all the data, or nothing if it fails. `other` has to have the same tables.
    pub(crate) fn replace_with(&mut self, other: &Connection) -> Result<(), OpenError> {
        self.connection
            .pragma_update(None, "query_only", false)
            // First, so no note can ever be applied to data that it does not come from.
            .and_then(|()| self.connection.execute("DELETE FROM undo_step", []))
            .map_err(|error| sqlite_error(&error))?;
        copy_pages(other, &mut self.connection)
    }

    fn transact<T, E: From<rusqlite::Error>>(
        &mut self,
        change: impl FnOnce(&Change) -> Result<T, E>,
    ) -> Result<T, E> {
        self.connection.pragma_update(None, "query_only", false)?;
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let now =
            transaction.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')", [], |row| {
                row.get(0)
            })?;
        let open = Change { transaction, now };
        let result = change(&open)?;
        open.transaction.commit()?;
        Ok(result)
    }
}

/// The notes are in a temporary table: SQLCipher keeps those in memory, and a rollback restores them
/// too.
fn record_undo_steps(connection: &Connection) -> rusqlite::Result<()> {
    // Without this, `INSERT OR REPLACE` would remove a row without firing its trigger.
    connection.pragma_update(None, "recursive_triggers", true)?;
    connection
        .execute_batch("CREATE TEMP TABLE undo_step (id INTEGER PRIMARY KEY, sql TEXT NOT NULL)")?;
    let tables: Vec<String> = connection
        .prepare(
            "SELECT name FROM main.sqlite_master WHERE type = 'table' AND name NOT GLOB 'sqlite_*'",
        )?
        .query_map([], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    for table in tables {
        let old_values: Vec<String> = connection
            .prepare("SELECT name, type FROM pragma_table_info(?1) WHERE name <> 'updated_at'")?
            .query_map([&table], |row| {
                let (column, kind): (String, String) = (row.get(0)?, row.get(1)?);
                Ok(format!(
                    "', {column} = ' || {}",
                    literal(&format!("OLD.{column}"), &kind)
                ))
            })?
            .collect::<Result<_, _>>()?;
        let old_values = old_values.join(" || ");
        connection.execute_batch(&format!(
            "CREATE TEMP TRIGGER undo_insert_{table} AFTER INSERT ON main.{table} BEGIN
                INSERT INTO undo_step (sql) VALUES (
                    'UPDATE {table} SET updated_at = ?1, deleted_at = ?1 WHERE id = ' || quote(NEW.id)
                );
            END;
            CREATE TEMP TRIGGER undo_update_{table} AFTER UPDATE ON main.{table} BEGIN
                INSERT INTO undo_step (sql) VALUES (
                    'UPDATE {table} SET updated_at = ?1' || {old_values} || ' WHERE id = ' || quote(NEW.id)
                );
            END;
            CREATE TEMP TRIGGER keep_{table} BEFORE DELETE ON main.{table} BEGIN
                SELECT RAISE(ABORT, 'set deleted_at instead');
            END;"
        ))?;
    }
    Ok(())
}

/// `quote` cuts a text at a NUL character, but not its bytes.
fn literal(value: &str, kind: &str) -> String {
    if kind == "TEXT" {
        format!("'CAST(' || quote(CAST({value} AS BLOB)) || ' AS TEXT)'")
    } else {
        format!("quote({value})")
    }
}
