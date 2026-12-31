//! Weekly copies of the database, and going back to one of them.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use jiff::{ToSpan as _, civil::DateTime};
use rusqlite::ErrorCode;

use crate::{
    copy::{accept_copy, write_copy},
    database::Database,
    key::Key,
    open::{OpenError, if_there, lock_folder, open_checked, open_with_key, with_suffix},
};

const DAYS_BETWEEN: i64 = 7;
const KEPT: usize = 8;

const WEEKLY: &str = "aduo-%Y-%m-%d-%H%M%S.db";
const BEFORE_RESTORE: &str = "aduo-before-restore-%Y-%m-%d-%H%M%S.db";
const UNOPENED: &str = "aduo-unopened-%Y-%m-%d-%H%M%S.db";

/// The copies of one database. `now` is always the local time.
///
/// Every function works with files and takes a while: never call one from `render`.
pub struct Backups {
    database: PathBuf,
    key: Key,
    folder: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backup {
    pub path: PathBuf,
    pub taken: DateTime,
}

pub struct WeeklyBackup {
    /// False when the last copy is recent and still good.
    pub made: bool,
    /// Copies that do not open any more. They are never deleted or replaced: tell the user.
    pub unreadable: Vec<(Backup, OpenError)>,
}

/// Its texts go to the log: they never include a key or a path.
#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    /// Moved, deleted, or on a disk that is not connected. It is never created again.
    #[error("the backup folder is missing")]
    FolderMissing,
    /// The disk of the backup folder when backing up, and the one of the data when restoring.
    #[error("the disk is full")]
    DiskFull,
    /// The copy is the problem. The data and the other copies are as they were.
    #[error("the copy does not work: {0}")]
    BadCopy(OpenError),
    #[error(transparent)]
    Other(OpenError),
}

impl From<OpenError> for BackupError {
    fn from(error: OpenError) -> Self {
        match error {
            OpenError::Database(ErrorCode::DiskFull) => Self::DiskFull,
            OpenError::File(error) if error.kind() == io::ErrorKind::StorageFull => Self::DiskFull,
            other => Self::Other(other),
        }
    }
}

impl From<io::Error> for BackupError {
    fn from(error: io::Error) -> Self {
        OpenError::from(error).into()
    }
}

impl Backups {
    /// `database` is the path given to [`open`](crate::open), and `folder` the one the user chose.
    pub fn new(database: &Path, key: Key, folder: &Path) -> Self {
        Self {
            database: database.into(),
            key,
            folder: folder.into(),
        }
    }

    /// Makes a copy when the last good one is a week old. Call it each time the app opens.
    ///
    /// Then it deletes the oldest copies, but only the ones that open and have 8 newer ones that
    /// open too.
    pub fn back_up_if_due(&self, now: DateTime) -> Result<WeeklyBackup, BackupError> {
        let _lock = lock_folder(&self.database)?;
        let today = now.date();
        let week_ago = today.saturating_sub(DAYS_BETWEEN.days());
        // A copy from the future comes from a wrong clock. It must not stop the weekly ones.
        let (recent, others): (Vec<_>, Vec<_>) = self
            .weekly()?
            .into_iter()
            .partition(|copy| copy.taken.date() > week_ago && copy.taken.date() <= today);

        let (good, mut unreadable) = self.check(recent);
        if !good.is_empty() {
            return Ok(WeeklyBackup {
                made: false,
                unreadable,
            });
        }
        self.save(&self.folder, WEEKLY, now)?;

        let (good, more_unreadable) = self.check(others);
        unreadable.extend(more_unreadable);
        for old in good.iter().skip(KEPT - 1) {
            // The new copy is safe. An old one that stays is deleted next week.
            let _ = fs::remove_file(&old.path);
        }
        Ok(WeeklyBackup {
            made: true,
            unreadable,
        })
    }

    /// The copies in the backup folder, newest first.
    pub fn weekly(&self) -> Result<Vec<Backup>, BackupError> {
        list(&self.folder, WEEKLY).map_err(|error| match error.kind() {
            io::ErrorKind::NotFound | io::ErrorKind::NotADirectory => BackupError::FolderMissing,
            _ => error.into(),
        })
    }

    /// What each restore replaced, newest first. They are next to the database and stay there.
    pub fn before_restore(&self) -> Result<Vec<Backup>, BackupError> {
        Ok(list(self.data_folder()?, BEFORE_RESTORE)?)
    }

    /// Replaces everything in `current` with `copy`. After an error, the data is as it was.
    ///
    /// Answers with a copy of what was there: restore that one to go back. The last change before
    /// this can not be undone any more.
    ///
    /// `Other(Damaged)` means that `current` got damaged while open: drop it and call
    /// [`restore_unopened`](Self::restore_unopened).
    pub fn restore(
        &self,
        current: &mut Database,
        copy: &Path,
        now: DateTime,
    ) -> Result<PathBuf, BackupError> {
        let _lock = lock_folder(&self.database)?;
        self.with_staged(copy, |staged| self.replace_data(current, staged, now))
    }

    /// Restores `copy` when [`open`](crate::open) gave no database: it is damaged, or there is none.
    ///
    /// Drop any [`Database`] of this file first: it would go on writing to the old one.
    ///
    /// A file that does not open stays next to the new one, as `aduo-unopened-…`. If the key is not
    /// in the keychain, call [`recover`](crate::recover) afterwards.
    pub fn restore_unopened(&self, copy: &Path, now: DateTime) -> Result<Database, BackupError> {
        let _lock = lock_folder(&self.database)?;
        self.with_staged(copy, |staged| {
            match open_with_key(&self.database, &self.key) {
                Ok(mut current) => {
                    self.replace_data(&mut current, staged, now)?;
                    Ok(current)
                }
                Err(error) if is_lost(&error) => self.replace_file(staged, now),
                Err(error) => Err(error.into()),
            }
        })
    }

    /// Prepares `copy` next to the database, checked and up to date. The copy itself never changes.
    fn with_staged<T>(
        &self,
        copy: &Path,
        restore: impl FnOnce(&Path) -> Result<T, BackupError>,
    ) -> Result<T, BackupError> {
        let folder = with_suffix(&self.database, ".restore");
        remove_folder(&folder)?;
        fs::create_dir(&folder)?;
        let staged = folder.join("aduo.db");
        let result = self
            .stage(copy, &staged)
            .map_err(|error| match error.into() {
                BackupError::Other(error) => BackupError::BadCopy(error),
                other => other,
            })
            .and_then(|()| restore(&staged))
            .map_err(|error| match error {
                // SQLite does not say why it can not create its journal, such as a full disk.
                BackupError::BadCopy(OpenError::Database(ErrorCode::CannotOpen))
                | BackupError::Other(OpenError::Database(ErrorCode::CannotOpen)) => {
                    fs::write(folder.join("probe"), [0; 4096])
                        .err()
                        .map_or(error, BackupError::from)
                }
                other => other,
            });
        // The restore is already decided. What stays here is removed by the next one.
        let _ = remove_folder(&folder);
        result
    }

    fn stage(&self, copy: &Path, staged: &Path) -> Result<(), OpenError> {
        drop(open_checked(copy, &self.key)?);
        let new = with_suffix(staged, ".new");
        write_copy(copy, &self.key, &new)?;
        accept_copy(&new, &self.key, staged)?;
        open_with_key(staged, &self.key).map(drop)
    }

    fn replace_data(
        &self,
        current: &mut Database,
        staged: &Path,
        now: DateTime,
    ) -> Result<PathBuf, BackupError> {
        let before = self.save(self.data_folder()?, BEFORE_RESTORE, now)?;
        current.replace_with(&open_checked(staged, &self.key)?)?;
        Ok(before)
    }

    /// There is a file at the path of the database at every moment. Without one, a start that
    /// comes after a crash would create an empty database.
    fn replace_file(&self, staged: &Path, now: DateTime) -> Result<Database, BackupError> {
        let aside = free_name(self.data_folder()?, UNOPENED, now)?;
        for journal in ["-journal", "-wal"] {
            if_there(fs::rename(
                with_suffix(&self.database, journal),
                with_suffix(&aside, journal),
            ))?;
        }
        if_there(fs::hard_link(&self.database, &aside))?;
        fs::rename(staged, &self.database)?;
        Ok(open_with_key(&self.database, &self.key)?)
    }

    fn save(&self, folder: &Path, format: &str, now: DateTime) -> Result<PathBuf, BackupError> {
        let new = folder.join("aduo-copy.new");
        write_copy(&self.database, &self.key, &new)?;
        let name = free_name(folder, format, now)?;
        accept_copy(&new, &self.key, &name).map_err(|error| {
            // SQLCipher copies a damaged page without an error, so the data can be the problem.
            match open_checked(&self.database, &self.key) {
                Ok(_) => BackupError::BadCopy(error),
                Err(own) => own.into(),
            }
        })?;
        Ok(name)
    }

    fn check(&self, copies: Vec<Backup>) -> (Vec<Backup>, Vec<(Backup, OpenError)>) {
        let (mut good, mut unreadable) = (Vec::new(), Vec::new());
        for copy in copies {
            match open_checked(&copy.path, &self.key) {
                Ok(_) => good.push(copy),
                Err(error) => unreadable.push((copy, error)),
            }
        }
        (good, unreadable)
    }

    fn data_folder(&self) -> io::Result<&Path> {
        self.database
            .parent()
            .ok_or(io::ErrorKind::InvalidInput.into())
    }
}

/// Whether the file can be replaced: it is gone, or no longer gives its data with this key.
fn is_lost(error: &OpenError) -> bool {
    match error {
        OpenError::Damaged
        | OpenError::WrongKey
        | OpenError::Database(ErrorCode::SystemIoFailure) => true,
        OpenError::File(error) => error.kind() == io::ErrorKind::NotFound,
        _ => false,
    }
}

fn list(folder: &Path, format: &str) -> io::Result<Vec<Backup>> {
    let mut copies = Vec::new();
    for file in fs::read_dir(folder)? {
        let file = file?;
        let taken = file
            .file_name()
            .to_str()
            .and_then(|name| DateTime::strptime(format, name).ok());
        if let Some(taken) = taken {
            copies.push(Backup {
                path: file.path(),
                taken,
            });
        }
    }
    copies.sort_by_key(|copy| std::cmp::Reverse(copy.taken));
    Ok(copies)
}

/// Never the name of another copy, not even of one made in the same second.
fn free_name(folder: &Path, format: &str, now: DateTime) -> io::Result<PathBuf> {
    let mut taken = now;
    loop {
        let path = folder.join(taken.strftime(format).to_string());
        if !fs::exists(&path)? {
            return Ok(path);
        }
        taken = taken.saturating_add(1.second());
    }
}

fn remove_folder(folder: &Path) -> io::Result<()> {
    if_there(fs::remove_dir_all(folder))
}
