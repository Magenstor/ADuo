use std::{
    fs::{self, File},
    path::Path,
};

use rusqlite::{
    Connection, ErrorCode, OpenFlags,
    backup::{Backup, StepResult},
};

use crate::{
    key::Key,
    open::{
        OpenError, connect, ignore_missing, open_checked, remove_database, sqlite_error,
        with_suffix,
    },
};

pub fn write_copy(source: &Path, key: &Key, new: &Path) -> Result<(), OpenError> {
    remove_database(new)?;
    let written = connect(source, key, OpenFlags::empty()).and_then(|source| {
        // SQLite does not say why it can not create a file, such as a full disk.
        File::create(new)?;
        let mut target = connect(new, key, OpenFlags::empty())?;
        target
            .pragma_update(None, "journal_mode", "MEMORY")
            .map_err(|error| sqlite_error(&error))?;
        copy_pages(&source, &mut target)?;
        target.close().map_err(|(_, error)| sqlite_error(&error))
    });
    if written.is_err() {
        remove_database(new)?;
    }
    written
}

pub fn accept_copy(new: &Path, key: &Key, name: &Path) -> Result<(), OpenError> {
    if let Err(error) = check_copy(new, key) {
        remove_database(new)?;
        return Err(error);
    }
    // SQLite would mix the journal of an older copy into this one.
    ignore_missing(fs::remove_file(with_suffix(name, "-journal")))?;
    fs::rename(new, name)?;
    Ok(())
}

/// All or nothing: SQLite undoes a copy that was cut short.
pub fn copy_pages(source: &Connection, target: &mut Connection) -> Result<(), OpenError> {
    let end = Backup::new(source, target)
        .and_then(|backup| backup.step(-1))
        .map_err(|error| sqlite_error(&error))?;
    if end == StepResult::Done {
        Ok(())
    } else {
        Err(OpenError::Database(ErrorCode::DatabaseBusy))
    }
}

pub fn check_copy(copy: &Path, key: &Key) -> Result<(), OpenError> {
    let healthy: String = open_checked(copy, key)?
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(|error| sqlite_error(&error))?;
    if healthy == "ok" {
        Ok(())
    } else {
        Err(OpenError::Damaged)
    }
}
