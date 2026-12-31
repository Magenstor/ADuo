//! Opens the encrypted database, or creates it the first time.

use std::{
    ffi::OsString,
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};

use rusqlite::{Connection, ErrorCode, OpenFlags};

use crate::{
    database::Database,
    key::Key,
    keychain::{KeyStore, KeychainUnavailable},
    migrations::{self, MIGRATIONS},
};

/// SQLCipher encrypts and signs the file in pages of this size.
const PAGE_BYTES: u64 = 4096;

/// What happened when the app asked for its database.
pub enum Opening {
    /// There was no data. Show the user the recovery code of this key.
    ///
    /// The app can die before anyone sees it, and the next start answers `Opened`. So keep a note
    /// of whether the user confirmed the code, and until then take the key from the [`KeyStore`].
    Created {
        database: Database,
        key: Key,
    },
    Opened(Database),
    /// There is data but the keychain has no key. Ask for the code and call [`recover`].
    NeedsRecoveryCode,
}

/// Its texts go to the log: they never include a key or a path.
#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    #[error(transparent)]
    Keychain(#[from] KeychainUnavailable),
    /// Also the answer when no page is readable: a file that is not ours, damage in its first 16
    /// bytes, or in the only page of a database without tables.
    #[error("the key does not open this file")]
    WrongKey,
    #[error("the file is damaged")]
    Damaged,
    /// Nothing was changed. Ask the user to update the app.
    #[error("a newer version of the app made this file")]
    NewerVersion,
    #[error("file error: {}", .0.kind())]
    File(#[from] io::Error),
    /// Only the code: the whole error can contain the path or the statement with the key.
    #[error("database error: {0:?}")]
    Database(ErrorCode),
}

/// Opens the app's database at `path` with the key in `keys`.
///
/// It only creates one when `path` holds nothing at all.
pub fn open(path: &Path, keys: &impl KeyStore) -> Result<Opening, OpenError> {
    // Two copies of the app starting at once would each make a key, and one would be lost.
    let _lock = lock_folder(path)?;

    let has_data = has_data(path)?;
    match keys.load()? {
        Some(key) if has_data => open_with_key(path, &key).map(Opening::Opened),
        None if has_data => Ok(Opening::NeedsRecoveryCode),
        saved => {
            let key = match saved {
                Some(key) => key,
                None => {
                    let key = Key::random()?;
                    // Before the file: a file without its key could never be opened.
                    keys.save(&key)?;
                    key
                }
            };
            let database = create(path, &key)?;
            Ok(Opening::Created { database, key })
        }
    }
}

/// Waits for its turn to create, copy or replace the database, until the answer is dropped.
pub fn lock_folder(database: &Path) -> io::Result<File> {
    let folder = database.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(folder)?;
    let lock = File::open(folder)?;
    lock.lock()?;
    Ok(lock)
}

/// Opens the app's database with the key of a recovery code, then saves that key in `keys`.
pub fn recover(path: &Path, keys: &impl KeyStore, key: &Key) -> Result<Database, OpenError> {
    let database = open_with_key(path, key)?;
    keys.save(key)?;
    Ok(database)
}

/// Opens an existing file, such as a copy in another folder, and brings it up to date. It does not
/// use the keychain.
pub fn open_with_key(path: &Path, key: &Key) -> Result<Database, OpenError> {
    let mut connection = open_checked(path, key)?;
    migrations::run(&mut connection, path, key, MIGRATIONS)?;
    Database::new(connection).map_err(|error| sqlite_error(&error))
}

pub fn open_checked(path: &Path, key: &Key) -> Result<Connection, OpenError> {
    // SQLite takes a file of 0 or 1 bytes for a new database and accepts any key.
    if fs::metadata(path)?.len() < PAGE_BYTES {
        return Err(OpenError::Damaged);
    }
    let database = connect(path, key, OpenFlags::empty())?;
    // One transaction, so nobody else can write while the pages are checked.
    let check = database
        .unchecked_transaction()
        .map_err(|error| sqlite_error(&error))?;
    // The first read checks the key, and undoes a write that was cut short.
    let read = check.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(()));
    match read.as_ref().map_err(sqlite_error) {
        Ok(()) | Err(OpenError::Damaged) => {}
        Err(other) => return Err(other),
    }

    // Every page is signed. The wrong key fails them all, and damage usually only some.
    let bad_pages = check
        .prepare("PRAGMA cipher_integrity_check")
        .and_then(|mut pages| {
            pages
                .query_map([], |_| Ok(()))?
                .collect::<Result<Vec<_>, _>>()
        })
        .map_err(|error| sqlite_error(&error))?
        .len() as u64;
    drop(check);
    let bytes = fs::metadata(path)?.len();
    match (read, bad_pages) {
        (Ok(()), 0) => Ok(database),
        (_, bad) if bytes == bad * PAGE_BYTES => Err(OpenError::WrongKey),
        _ => Err(OpenError::Damaged),
    }
}

/// Builds the file under another name, so `path` never holds a half-made database.
fn create(path: &Path, key: &Key) -> Result<Database, OpenError> {
    let new = with_suffix(path, ".new");
    remove_database(&new)?;
    let database = connect(&new, key, OpenFlags::SQLITE_OPEN_CREATE)?;
    // Spells "ADuo". SQLite writes nothing to disk until there is something to store.
    database
        .execute_batch("PRAGMA application_id = 0x4144756F")
        .map_err(|error| sqlite_error(&error))?;
    database
        .close()
        .map_err(|(_, error)| sqlite_error(&error))?;
    fs::rename(&new, path)?;
    open_with_key(path, key)
}

pub fn remove_database(path: &Path) -> io::Result<()> {
    if_there(fs::remove_file(path))?;
    if_there(fs::remove_file(with_suffix(path, "-journal")))
}

/// Accepts that the file of an operation did not exist.
pub fn if_there(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

pub fn connect(path: &Path, key: &Key, extra: OpenFlags) -> Result<Connection, OpenError> {
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX | extra;
    let database =
        Connection::open_with_flags(path, flags).map_err(|error| sqlite_error(&error))?;
    let hex: String = key.as_bytes().iter().map(|b| format!("{b:02x}")).collect();
    database
        .execute_batch(&format!("PRAGMA key = \"x'{hex}'\""))
        .map_err(|error| sqlite_error(&error))?;
    Ok(database)
}

/// Also true for what a lost database leaves next to it: a new one must not be mixed with that.
fn has_data(path: &Path) -> io::Result<bool> {
    for suffix in ["", "-journal", "-wal"] {
        // Does not follow links: one to a disk that is not connected still counts.
        match fs::symlink_metadata(with_suffix(path, suffix)) {
            Ok(_) => return Ok(true),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(false)
}

pub fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path);
    name.push(suffix);
    name.into()
}

pub fn sqlite_error(error: &rusqlite::Error) -> OpenError {
    match error.sqlite_error_code() {
        Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => OpenError::Damaged,
        Some(code) => OpenError::Database(code),
        None => OpenError::Database(ErrorCode::Unknown),
    }
}
