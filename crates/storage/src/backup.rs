use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};

use jiff::{ToSpan as _, civil::DateTime};
use rusqlite::ErrorCode;

use crate::{
    copy::{accept_copy, check_copy, write_copy},
    database::Database,
    key::Key,
    open::{
        OpenError, ignore_missing, lock_folder, open_checked, open_with_key, remove_database,
        with_suffix,
    },
};

const DAYS_BETWEEN: i64 = 7;
const KEPT: usize = 8;

const WEEKLY: &str = "aduo-%Y-%m-%d-%H%M%S.db";
const BEFORE_RESTORE: &str = "aduo-before-restore-%Y-%m-%d-%H%M%S.db";
const UNFINISHED: &str = "aduo-copy.new";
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
    pub made: Result<bool, BackupError>,
    /// Copies that do not open any more. They are never deleted or replaced: tell the user.
    pub unreadable: Vec<(Backup, OpenError)>,
}

/// Its texts go to the log: they never include a key or a path.
#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    /// Moved, deleted, or on a disk that is not connected. It is never created again.
    #[error("the backup folder is missing")]
    FolderMissing,
    /// The disk of the data, or also the one of the backup folder when backing up.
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
    pub fn back_up_if_due(&self, now: DateTime) -> WeeklyBackup {
        let mut unreadable = Vec::new();
        let made = self
            .make_weekly(now, &mut unreadable)
            .map_err(|error| match self.weekly() {
                Err(BackupError::FolderMissing) => BackupError::FolderMissing,
                _ => error,
            });
        WeeklyBackup { made, unreadable }
    }

    fn make_weekly(
        &self,
        now: DateTime,
        unreadable: &mut Vec<(Backup, OpenError)>,
    ) -> Result<bool, BackupError> {
        let _lock = lock_folder(&self.database)?;
        let today = now.date();
        let week_ago = today.saturating_sub(DAYS_BETWEEN.days());
        let (from_the_future, past): (Vec<_>, Vec<_>) = self
            .weekly()?
            .into_iter()
            .partition(|copy| copy.taken.date() > today);
        let (recent, old): (Vec<_>, Vec<_>) = past
            .into_iter()
            .partition(|copy| copy.taken.date() > week_ago);

        if !self.check(recent, unreadable).is_empty() {
            return Ok(false);
        }
        let saved = self.save_weekly(now);
        self.check(from_the_future, unreadable);
        let good = self.check(old, unreadable);
        saved?;
        for old in good.iter().skip(KEPT - 1) {
            let _ = fs::remove_file(&old.path);
        }
        Ok(true)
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
                Ok(mut current) => match self.replace_data(&mut current, staged, now) {
                    Ok(_) => Ok(current),
                    Err(BackupError::Other(OpenError::Damaged)) => {
                        drop(current);
                        self.replace_file(staged, now)
                    }
                    Err(error) => Err(error),
                },
                Err(error) if can_be_replaced(&error) => self.replace_file(staged, now),
                Err(error) => Err(error.into()),
            }
        })
    }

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
        let new = self.checked_copy()?;
        let before = free_name(self.data_folder()?, BEFORE_RESTORE, now)?;
        fs::rename(new, &before)?;
        current.replace_with(&open_checked(staged, &self.key)?)?;
        Ok(before)
    }

    fn replace_file(&self, staged: &Path, now: DateTime) -> Result<Database, BackupError> {
        self.keep_aside_without_removing(now)?;
        fs::rename(staged, &self.database)?;
        Ok(open_with_key(&self.database, &self.key)?)
    }

    fn keep_aside_without_removing(&self, now: DateTime) -> io::Result<()> {
        let aside = free_name(self.data_folder()?, UNOPENED, now)?;
        for journal in ["-journal", "-wal"] {
            ignore_missing(fs::rename(
                with_suffix(&self.database, journal),
                with_suffix(&aside, journal),
            ))?;
        }
        ignore_missing(fs::hard_link(&self.database, &aside))
    }

    fn checked_copy(&self) -> Result<PathBuf, BackupError> {
        let new = with_suffix(&self.database, ".copy");
        write_copy(&self.database, &self.key, &new)?;
        if let Err(error) = check_copy(&new, &self.key) {
            remove_database(&new)?;
            // SQLCipher copies a damaged page without an error, so the data can be the problem.
            return Err(match check_copy(&self.database, &self.key) {
                Ok(()) => BackupError::BadCopy(error),
                Err(own) => own.into(),
            });
        }
        Ok(new)
    }

    /// The database is free again before the backup disk is used: that one can be slow or hang.
    fn save_weekly(&self, now: DateTime) -> Result<(), BackupError> {
        let local = self.checked_copy()?;
        let new = self.folder.join(UNFINISHED);
        let moved = remove_database(&new)
            .and_then(|()| fs::copy(&local, &new))
            .and_then(|_| File::open(&new)?.sync_all())
            .and_then(|()| free_name(&self.folder, WEEKLY, now));
        remove_database(&local)?;
        match moved {
            Ok(name) => accept_copy(&new, &self.key, &name).map_err(BackupError::BadCopy),
            Err(error) => {
                // The first error is the one that explains what happened.
                let _ = remove_database(&new);
                Err(error.into())
            }
        }
    }

    fn check(&self, copies: Vec<Backup>, unreadable: &mut Vec<(Backup, OpenError)>) -> Vec<Backup> {
        let mut good = Vec::new();
        for copy in copies {
            match open_checked(&copy.path, &self.key) {
                Ok(_) => good.push(copy),
                Err(error) => unreadable.push((copy, error)),
            }
        }
        good
    }

    fn data_folder(&self) -> io::Result<&Path> {
        self.database
            .parent()
            .ok_or(io::ErrorKind::InvalidInput.into())
    }
}

fn can_be_replaced(error: &OpenError) -> bool {
    match error {
        OpenError::Damaged
        | OpenError::WrongKey
        | OpenError::Database(ErrorCode::SystemIoFailure | ErrorCode::ConstraintViolation) => true,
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
    ignore_missing(fs::remove_dir_all(folder))
}
