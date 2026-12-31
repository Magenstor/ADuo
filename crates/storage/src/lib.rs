//! Encrypted SQLite, migrations, the single write function and backups.

mod backup;
mod copy;
mod database;
mod key;
mod keychain;
mod migrations;
mod open;

#[cfg(test)]
mod tests;

pub use backup::{Backup, BackupError, Backups, WeeklyBackup};
pub use database::{Change, Database};
pub use key::{CodeError, Key};
pub use keychain::{KeyStore, Keychain, KeychainUnavailable};
pub use open::{OpenError, Opening, open, open_with_key, recover};
