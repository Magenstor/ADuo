//! Opens real files in a temporary folder, with keys that never reach the keychain.

mod backup;
mod database;
mod migrations;

use std::{
    env, fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    process::{self, Command, Stdio},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    thread,
    time::{Duration, Instant},
};

use rusqlite::Connection;

use crate::open::open_checked;
use crate::{
    CodeError, Key, KeyStore, KeychainUnavailable, OpenError, Opening, open, open_with_key, recover,
};

/// Invented, and long enough not to appear in random bytes by chance.
const CONCEPT: &str = "Cena de prueba en el puerto";

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = env::temp_dir().join(format!("aduo-storage-{name}-{}", process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn database(&self) -> PathBuf {
        self.0.join("aduo.db")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[derive(Default)]
struct MemoryKeys {
    key: Mutex<Option<Key>>,
    locked: AtomicBool,
    read_only: AtomicBool,
}

impl KeyStore for MemoryKeys {
    fn load(&self) -> Result<Option<Key>, KeychainUnavailable> {
        if self.locked.load(Relaxed) {
            return Err(KeychainUnavailable);
        }
        Ok(self.key.lock().unwrap().clone())
    }

    fn save(&self, key: &Key) -> Result<(), KeychainUnavailable> {
        if self.locked.load(Relaxed) || self.read_only.load(Relaxed) {
            return Err(KeychainUnavailable);
        }
        *self.key.lock().unwrap() = Some(key.clone());
        Ok(())
    }
}

/// Creates the database with `rows` saved concepts and returns its key.
fn create(path: &Path, keys: &MemoryKeys, rows: u32) -> Key {
    let Ok(Opening::Created { database, key }) = open(path, keys) else {
        panic!("it should create the database");
    };
    let database = database.connection;
    database
        .execute_batch("CREATE TABLE probe(concept TEXT NOT NULL)")
        .unwrap();
    insert(&database, rows);
    key
}

fn insert(database: &Connection, rows: u32) {
    for _ in 0..rows {
        database
            .execute("INSERT INTO probe VALUES (?1)", [CONCEPT])
            .unwrap();
    }
}

fn count(database: &Connection) -> u32 {
    database
        .query_row(
            "SELECT count(*) FROM probe WHERE concept = ?1",
            [CONCEPT],
            |row| row.get(0),
        )
        .unwrap()
}

fn failure<T>(result: Result<T, OpenError>) -> OpenError {
    result.err().expect("it should not open")
}

fn contains(bytes: &[u8], text: &str) -> bool {
    bytes
        .windows(text.len())
        .any(|part| part == text.as_bytes())
}

#[test]
fn the_file_shows_nothing_to_other_programs() {
    let folder = Folder::new("unreadable");
    let path = folder.database();
    create(&path, &MemoryKeys::default(), 3);

    let bytes = fs::read(&path).unwrap();
    for text in [CONCEPT, "probe", "movement", "SQLite format 3"] {
        assert!(!contains(&bytes, text), "{text}");
    }
    // The control: the same search finds the text in a file that is not encrypted.
    let plain = folder.0.join("plain.db");
    let database = Connection::open(&plain).unwrap();
    database
        .execute_batch("CREATE TABLE probe(concept TEXT NOT NULL)")
        .unwrap();
    insert(&database, 1);
    assert!(contains(&fs::read(&plain).unwrap(), CONCEPT));

    let read = Command::new("sqlite3")
        .arg(&path)
        .arg("SELECT * FROM probe")
        .output()
        .unwrap();
    assert!(!read.status.success());
    assert!(read.stdout.is_empty());
}

#[test]
fn it_opens_again_with_the_saved_key() {
    let folder = Folder::new("again");
    let (path, keys) = (folder.database(), MemoryKeys::default());
    let key = create(&path, &keys, 2);
    assert_eq!(keys.load(), Ok(Some(key)));

    let Ok(Opening::Opened(database)) = open(&path, &keys) else {
        panic!("it should open the database");
    };
    assert_eq!(count(&database.connection), 2);
}

#[test]
fn without_the_key_it_asks_for_the_code_and_leaves_the_file_alone() {
    let folder = Folder::new("no-key");
    let (path, keys) = (folder.database(), MemoryKeys::default());
    let code = create(&path, &keys, 2).recovery_code();
    let before = fs::read(&path).unwrap();

    *keys.key.lock().unwrap() = None;
    assert!(matches!(open(&path, &keys), Ok(Opening::NeedsRecoveryCode)));
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(keys.load(), Ok(None));

    let key = Key::from_recovery_code(&code).unwrap();
    assert_eq!(count(&recover(&path, &keys, &key).unwrap().connection), 2);
    assert!(matches!(open(&path, &keys), Ok(Opening::Opened(_))));
}

#[test]
fn a_code_from_other_data_does_not_replace_the_saved_key() {
    let folder = Folder::new("other-code");
    let (path, keys) = (folder.database(), MemoryKeys::default());
    let key = create(&path, &keys, 1);

    let error = failure(recover(&path, &keys, &Key::random().unwrap()));
    assert!(matches!(error, OpenError::WrongKey));
    assert_eq!(keys.load(), Ok(Some(key)));
}

#[test]
fn a_copy_in_another_folder_opens_with_the_code() {
    let (home, away) = (Folder::new("home"), Folder::new("away"));
    let code = create(&home.database(), &MemoryKeys::default(), 3).recovery_code();
    fs::copy(home.database(), away.database()).unwrap();
    drop(home);

    let key = Key::from_recovery_code(&code).unwrap();
    assert_eq!(
        count(&open_with_key(&away.database(), &key).unwrap().connection),
        3
    );
}

#[test]
fn the_wrong_key_a_damaged_file_and_a_locked_keychain_are_different_errors() {
    let folder = Folder::new("errors");
    let (path, keys) = (folder.database(), MemoryKeys::default());
    let key = create(&path, &keys, 500);
    let good = fs::read(&path).unwrap();

    let other = Key::random().unwrap();
    assert!(matches!(
        failure(open_with_key(&path, &other)),
        OpenError::WrongKey
    ));

    // The first page, a page in the middle, the last byte, then files cut to several sizes.
    let mut damaged: Vec<_> = [100, good.len() / 2, good.len() - 1]
        .map(|at| {
            let mut bytes = good.clone();
            bytes[at] ^= 1;
            bytes
        })
        .into();
    damaged.extend([good.len() - 1000, 4096, 4095, 1, 0].map(|size| good[..size].to_vec()));
    for (case, bytes) in damaged.iter().enumerate() {
        fs::write(&path, bytes).unwrap();
        let error = failure(open_with_key(&path, &key));
        assert!(matches!(error, OpenError::Damaged), "{case}: {error}");
        assert_eq!(&fs::read(&path).unwrap(), bytes, "{case}");
    }

    fs::write(&path, &good).unwrap();
    keys.locked.store(true, Relaxed);
    assert!(matches!(
        failure(open(&path, &keys)),
        OpenError::Keychain(KeychainUnavailable)
    ));
    assert_eq!(fs::read(&path).unwrap(), good);
}

#[test]
fn a_keychain_that_fails_creates_nothing() {
    let folder = Folder::new("locked");
    let path = folder.database();
    let (locked, read_only) = (MemoryKeys::default(), MemoryKeys::default());
    locked.locked.store(true, Relaxed);
    read_only.read_only.store(true, Relaxed);
    for keys in [locked, read_only] {
        failure(open(&path, &keys));
        assert!(!path.exists());
    }
}

#[test]
fn several_first_starts_at_once_agree_on_one_key() {
    for round in 0..10 {
        let folder = Folder::new(&format!("at-once-{round}"));
        let (path, keys) = (folder.database(), MemoryKeys::default());
        let created: Vec<Key> = thread::scope(|scope| {
            let starts: Vec<_> = (0..6).map(|_| scope.spawn(|| open(&path, &keys))).collect();
            starts
                .into_iter()
                .filter_map(|start| match start.join().unwrap().ok().unwrap() {
                    Opening::Created { key, .. } => Some(key),
                    Opening::Opened(_) => None,
                    Opening::NeedsRecoveryCode => panic!("the key was saved before the file"),
                })
                .collect()
        });
        assert_eq!(created.len(), 1);
        assert_eq!(keys.load().unwrap().as_ref(), created.first());
    }
}

#[test]
fn a_first_start_that_was_cut_short_starts_over_with_the_same_key() {
    let folder = Folder::new("first-start");
    let (path, keys) = (folder.database(), MemoryKeys::default());
    let saved = Key::random().unwrap();
    keys.save(&saved).unwrap();
    fs::write(folder.0.join("aduo.db.new"), "half").unwrap();

    let Ok(Opening::Created { key, .. }) = open(&path, &keys) else {
        panic!("it should create the database");
    };
    assert_eq!(key, saved);
}

#[test]
fn it_never_creates_a_database_over_the_remains_of_another() {
    let folder = Folder::new("remains");
    let path = folder.database();
    for suffix in ["-journal", "-wal"] {
        let remains = folder.0.join(format!("aduo.db{suffix}"));
        fs::write(&remains, "remains").unwrap();
        let opening = open(&path, &MemoryKeys::default());
        assert!(matches!(opening, Ok(Opening::NeedsRecoveryCode)));
        assert!(!path.exists());
        fs::remove_file(remains).unwrap();
    }

    // A link to a disk that is not connected.
    symlink(folder.0.join("unplugged/aduo.db"), &path).unwrap();
    let opening = open(&path, &MemoryKeys::default());
    assert!(matches!(opening, Ok(Opening::NeedsRecoveryCode)));
    assert!(fs::symlink_metadata(&path).unwrap().is_symlink());
}

const WRITER_FOLDER: &str = "ADUO_TEST_WRITER_FOLDER";
const WRITER_CODE: &str = "ADUO_TEST_WRITER_CODE";

/// The other half of the next test: it writes without finishing until it is killed.
#[test]
#[ignore = "only the next test runs it, in another process"]
fn unfinished_writer() {
    let (Ok(folder), Ok(code)) = (env::var(WRITER_FOLDER), env::var(WRITER_CODE)) else {
        return;
    };
    let folder = PathBuf::from(folder);
    let key = Key::from_recovery_code(&code).unwrap();
    let database = open_checked(&folder.join("aduo.db"), &key).unwrap();
    // A tiny cache, so the unfinished change reaches the file.
    database
        .execute_batch("PRAGMA cache_size = 1; BEGIN; DELETE FROM probe WHERE rowid % 2 = 0")
        .unwrap();
    insert(&database, 5_000);
    fs::write(folder.join("writing"), "").unwrap();
    thread::sleep(Duration::from_secs(60));
}

#[test]
fn a_write_cut_by_a_kill_leaves_the_data_as_it_was() {
    let folder = Folder::new("kill");
    let path = folder.database();
    let key = create(&path, &MemoryKeys::default(), 1_000);
    let before = fs::read(&path).unwrap();

    let mut writer = Command::new(env::current_exe().unwrap())
        .args(["--exact", "tests::unfinished_writer", "--ignored"])
        .env(WRITER_FOLDER, &folder.0)
        .env(WRITER_CODE, key.recovery_code())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    while !folder.0.join("writing").exists() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    writer.kill().unwrap();
    writer.wait().unwrap();

    // The kill came in the middle: the file has changed and the journal is still there.
    assert_ne!(fs::read(&path).unwrap(), before);
    assert!(folder.0.join("aduo.db-journal").exists());

    // Not even trying the wrong key first loses anything.
    let other = Key::random().unwrap();
    assert!(matches!(
        failure(open_with_key(&path, &other)),
        OpenError::WrongKey
    ));
    assert_eq!(
        count(&open_with_key(&path, &key).unwrap().connection),
        1_000
    );
}

#[test]
fn every_wrong_character_and_every_swap_in_the_code_is_caught() {
    let key = Key::random().unwrap();
    let code: Vec<char> = key.recovery_code().chars().collect();
    let read = |code: &[char]| Key::from_recovery_code(&code.iter().collect::<String>());
    assert_eq!(read(&code), Ok(key));

    for at in (0..code.len()).filter(|at| code[*at] != '-') {
        for wrong in "0123456789ABCDEFGHJKMNPQRSTVWXYZ".chars() {
            let mut typed = code.clone();
            typed[at] = wrong;
            if typed != code {
                assert_eq!(read(&typed), Err(CodeError::Checksum));
            }
        }
        let next = (at + 1..code.len()).find(|next| code[*next] != '-');
        if let Some(next) = next.filter(|next| code[*next] != code[at]) {
            let mut typed = code.clone();
            typed.swap(at, next);
            assert_eq!(read(&typed), Err(CodeError::Checksum));
        }
        let mut typed = code.clone();
        typed.remove(at);
        assert_eq!(read(&typed), Err(CodeError::Length));
        typed.insert(at, 'U');
        assert_eq!(read(&typed), Err(CodeError::UnknownCharacter));
    }
}

#[test]
fn the_code_is_forgiving_about_how_it_is_typed() {
    // Eight ones, then zeros: the characters that people confuse.
    let mut bytes = [0; 32];
    bytes[..5].copy_from_slice(&[0x08, 0x42, 0x10, 0x84, 0x21]);
    let key = Key::from_bytes(&bytes).unwrap();
    let code = key.recovery_code();
    assert!(code.starts_with("1111-1111-0000-"), "{code}");
    let groups: Vec<_> = code.split('-').collect();
    assert_eq!(groups.len(), 14);
    assert!(groups.iter().all(|group| group.len() == 4));

    for typed in [
        code.to_lowercase(),
        code.replace('-', ""),
        code.replace('-', " — "),
        code.replace('-', "\u{2011}"),
        format!(" {code}\n"),
        code.replace('0', "O").replace('1', "l"),
        code.replace('0', "o").replace('1', "I"),
    ] {
        assert_eq!(Key::from_recovery_code(&typed).as_ref(), Ok(&key));
    }
}

#[test]
fn errors_never_show_the_key_or_the_path() {
    let folder = Folder::new("quiet");
    let path = folder.database();
    let key = create(&path, &MemoryKeys::default(), 1);
    let hex: String = key.as_bytes().iter().map(|b| format!("{b:02x}")).collect();

    let folder_as_file = failure(open_with_key(&folder.0, &key));
    let missing = failure(open_with_key(&folder.0.join("missing.db"), &key));
    let wrong = failure(open_with_key(&path, &Key::random().unwrap()));
    let mut texts = vec![format!("{key:?}")];
    for error in [folder_as_file, missing, wrong] {
        texts.push(format!("{error} {error:?}"));
    }
    for text in texts {
        let lower = text.to_lowercase();
        assert!(!lower.contains(&hex), "{text}");
        assert!(!text.contains(&key.recovery_code()), "{text}");
        assert!(!text.contains("aduo-storage"), "{text}");
    }
}
