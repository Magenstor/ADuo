use jiff::{
    ToSpan as _,
    civil::{DateTime, date},
};
use rusqlite::types::Value;

use super::{
    migrations::{contents, fixture_key, latest_fixture, rows},
    *,
};
use crate::{BackupError, Backups, Database, copy::accept_copy, open::with_suffix};

const NOW: DateTime = date(2026, 12, 1).at(10, 0, 0, 0);

struct Setup {
    data: Folder,
    copies: Folder,
    database: Database,
}

impl Setup {
    fn new(name: &str) -> Self {
        let data = Folder::new(&format!("{name}-data"));
        let copies = Folder::new(&format!("{name}-copies"));
        let database = open_with_key(&latest_fixture(&data), &fixture_key()).unwrap();
        Self {
            data,
            copies,
            database,
        }
    }

    fn backups(&self) -> Backups {
        Backups::new(&self.data.database(), fixture_key(), &self.copies.0)
    }

    fn weekly(&self, now: DateTime) -> PathBuf {
        assert!(self.backups().back_up_if_due(now).made.unwrap());
        self.backups().weekly().unwrap()[0].path.clone()
    }

    fn contents(&self) -> Contents {
        contents(&self.database.connection)
    }

    fn rename_tags(&mut self, name: &str) {
        rename_tags(&mut self.database, name);
    }
}

type Contents = Vec<Vec<Vec<Value>>>;

fn rename_tags(database: &mut Database, name: &str) {
    database
        .write(|change| change.execute("UPDATE tag SET name = ?1", [name]))
        .unwrap();
}

fn add_tags(database: &mut Database, count: u32) {
    database
        .write(|change| {
            change.execute(
                "WITH RECURSIVE n (n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM n WHERE n < ?1)
                INSERT INTO tag (id, name, created_at, updated_at)
                SELECT printf('01900000-0000-7000-8000-%012x', n + 1000000), 'inventada', ?2, ?2
                FROM n",
                (count, change.now()),
            )
        })
        .unwrap();
}

fn contents_of(path: &Path) -> Contents {
    contents(&open_checked(path, &fixture_key()).unwrap())
}

fn flip_a_byte(path: &Path) -> Vec<u8> {
    let mut bytes = fs::read(path).unwrap();
    let middle = bytes.len() / 2;
    bytes[middle] ^= 1;
    fs::write(path, &bytes).unwrap();
    bytes
}

fn files(folder: &Folder) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(&folder.0)
        .unwrap()
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn error<T>(result: Result<T, BackupError>) -> BackupError {
    result.err().expect("it should fail")
}

#[test]
fn a_copy_opens_with_the_recovery_code_and_has_the_same_data() {
    let setup = Setup::new("same-data");
    let copy = setup.weekly(NOW);
    assert!(!contains(&fs::read(&copy).unwrap(), "Mercado"));

    let elsewhere = Folder::new("same-data-elsewhere");
    fs::copy(copy, elsewhere.database()).unwrap();
    let key = Key::from_recovery_code(&fixture_key().recovery_code()).unwrap();
    let opened = open_with_key(&elsewhere.database(), &key).unwrap();
    assert_eq!(contents(&opened.connection), setup.contents());
}

#[test]
fn there_is_one_copy_a_week_and_only_one_after_a_month() {
    let setup = Setup::new("weekly");
    let made = |days: i64| {
        let now = NOW.saturating_add(days.days());
        setup.backups().back_up_if_due(now).made.unwrap()
    };
    let days = [0, 0, 6, 7, 8, 13, 14, 44, 44, 45, 50, 51];
    assert_eq!(
        days.map(made),
        [
            true, false, false, true, false, false, true, true, false, false, false, true
        ]
    );
    assert_eq!(
        files(&setup.copies),
        [
            "aduo-2026-12-01-100000.db",
            "aduo-2026-12-08-100000.db",
            "aduo-2026-12-15-100000.db",
            "aduo-2027-01-14-100000.db",
            "aduo-2027-01-21-100000.db",
        ]
    );
}

#[test]
fn a_copy_from_a_wrong_clock_does_not_stop_the_next_ones() {
    let setup = Setup::new("clock");
    for year in 0..9 {
        setup.weekly(date(2090 + year, 1, 1).at(0, 0, 0, 0));
    }
    let result = setup.backups().back_up_if_due(NOW);
    assert!(result.made.unwrap());
    for week in 1..8_i64 {
        setup
            .backups()
            .back_up_if_due(NOW.saturating_add((week * 7).days()))
            .made
            .unwrap();
    }
    assert_eq!(setup.backups().weekly().unwrap().len(), 8 + 8);
}

#[test]
fn it_keeps_the_last_8_good_copies_and_every_one_it_can_not_open() {
    let setup = Setup::new("keep");
    let foreign = setup.copies.0.join("aduo-2020-01-01-100000.db");
    let other = Folder::new("keep-other");
    create(&other.database(), &MemoryKeys::default(), 1);
    fs::copy(other.database(), &foreign).unwrap();
    fs::write(setup.copies.0.join("notes.db"), "mine").unwrap();

    let mut copies: Vec<PathBuf> = (0..10)
        .map(|week: i64| setup.weekly(NOW.saturating_add((week * 7).days())))
        .collect();
    let gone = copies.drain(..2);
    assert!(gone.into_iter().all(|copy| !copy.exists()));
    assert!(copies.iter().all(|copy| copy.exists()));

    for copy in &copies[1..] {
        flip_a_byte(copy);
    }
    let result = setup
        .backups()
        .back_up_if_due(NOW.saturating_add(70.days()));
    assert!(result.made.unwrap());
    assert_eq!(result.unreadable.len(), 8);
    assert!(copies.iter().all(|copy| copy.exists()));
    assert!(foreign.exists());
    assert_eq!(files(&setup.copies).len(), 11);
}

#[test]
fn a_recent_copy_that_got_damaged_is_reported_and_another_is_made() {
    let setup = Setup::new("rot");
    let copy = setup.weekly(NOW);
    let damaged = flip_a_byte(&copy);

    let result = setup.backups().back_up_if_due(NOW);
    assert!(result.made.unwrap());
    let [(reported, OpenError::Damaged)] = &result.unreadable[..] else {
        panic!("it should report the copy");
    };
    assert_eq!(reported.path, copy);
    assert_eq!(fs::read(&copy).unwrap(), damaged);
    let newest = &setup.backups().weekly().unwrap()[0].path;
    assert_ne!(newest, &copy);
    assert_eq!(contents_of(newest), setup.contents());
}

#[test]
fn a_new_copy_that_is_damaged_does_not_replace_a_good_one() {
    let setup = Setup::new("accept");
    let good = setup.weekly(NOW);
    let before = fs::read(&good).unwrap();
    let new = setup.copies.0.join("aduo-copy.new");
    fs::copy(&good, &new).unwrap();
    flip_a_byte(&new);

    let refused = failure(accept_copy(&new, &fixture_key(), &good));
    assert!(matches!(refused, OpenError::Damaged));
    assert_eq!(fs::read(&good).unwrap(), before);
    assert!(!new.exists());
}

#[test]
fn damaged_data_makes_no_copy_and_deletes_none() {
    let setup = Setup::new("bad-data");
    for week in 0..8_i64 {
        setup.weekly(NOW.saturating_add((week * 7).days()));
    }
    let before = files(&setup.copies);
    flip_a_byte(&setup.data.database());

    let later = NOW.saturating_add(90.days());
    let result = error(setup.backups().back_up_if_due(later).made);
    assert!(
        matches!(result, BackupError::Other(OpenError::Damaged)),
        "{result:?}"
    );
    assert_eq!(files(&setup.copies), before);
}

#[test]
fn without_its_folder_it_says_so_and_the_data_still_works() {
    let mut setup = Setup::new("no-folder");
    let folder = setup.copies.0.clone();
    fs::remove_dir_all(&folder).unwrap();
    let result = error(setup.backups().back_up_if_due(NOW).made);
    assert!(matches!(result, BackupError::FolderMissing));
    assert!(!folder.exists());

    fs::write(&folder, "a file").unwrap();
    let result = error(setup.backups().back_up_if_due(NOW).made);
    assert!(matches!(result, BackupError::FolderMissing));
    fs::remove_file(&folder).unwrap();

    setup.rename_tags("sigue");
    assert!(setup.database.undo().unwrap());
}

#[test]
fn a_restore_brings_back_the_copy_and_can_be_reverted() {
    let mut setup = Setup::new("restore");
    let old = setup.contents();
    let copy = setup.weekly(NOW);
    let copy_bytes = fs::read(&copy).unwrap();
    add_tags(&mut setup.database, 5_000);
    setup.rename_tags("nueva");
    let new = setup.contents();

    let backups = setup.backups();
    let read: rusqlite::Result<()> = setup.database.read(|_| Ok(()));
    read.unwrap();
    let before = backups.restore(&mut setup.database, &copy, NOW).unwrap();
    assert_eq!(setup.contents(), old);
    assert_eq!(fs::read(&copy).unwrap(), copy_bytes);
    assert_eq!(backups.before_restore().unwrap()[0].path, before);

    let after = backups.restore(&mut setup.database, &before, NOW).unwrap();
    assert_ne!(after, before);
    assert_eq!(setup.contents(), new);
    assert_eq!(contents_of(&before), new);
    assert_eq!(contents_of(&after), old);

    drop(setup.database);
    assert_eq!(contents_of(&setup.data.database()), new);
    assert_eq!(files(&setup.data).len(), 3);
}

#[test]
fn a_restore_leaves_nothing_to_undo_and_later_changes_can_be_undone() {
    let mut setup = Setup::new("restore-undo");
    let copy = setup.weekly(NOW);
    setup.rename_tags("nueva");

    let backups = setup.backups();
    backups.restore(&mut setup.database, &copy, NOW).unwrap();
    let restored = setup.contents();
    assert!(!setup.database.undo().unwrap());
    assert_eq!(setup.contents(), restored);

    setup.rename_tags("otra");
    assert_ne!(setup.contents(), restored);
    assert!(setup.database.undo().unwrap());
    let names = "SELECT name, deleted_at FROM tag";
    let fixture = open_checked(&copy, &fixture_key()).unwrap();
    assert_eq!(
        rows(&setup.database.connection, names),
        rows(&fixture, names)
    );
}

#[test]
fn a_copy_that_does_not_work_changes_nothing() {
    let mut setup = Setup::new("bad-copy");
    let good = setup.weekly(NOW);
    let bad = setup.copies.0.join("bad.db");
    setup.rename_tags("nueva");
    let before = setup.contents();
    let backups = setup.backups();
    let mut refused = |copy: &Path| {
        let result = error(backups.restore(&mut setup.database, copy, NOW));
        let BackupError::BadCopy(reason) = result else {
            panic!("{result:?}");
        };
        assert_eq!(contents(&setup.database.connection), before);
        reason
    };

    fs::copy(&good, &bad).unwrap();
    flip_a_byte(&bad);
    assert!(matches!(refused(&bad), OpenError::Damaged));

    let other = Folder::new("bad-copy-other");
    create(&other.database(), &MemoryKeys::default(), 1);
    assert!(matches!(refused(&other.database()), OpenError::WrongKey));

    fs::copy(&good, &bad).unwrap();
    open_checked(&bad, &fixture_key())
        .unwrap()
        .execute_batch("PRAGMA user_version = 99")
        .unwrap();
    assert!(matches!(refused(&bad), OpenError::NewerVersion));

    let missing = setup.copies.0.join("missing.db");
    assert!(matches!(refused(&missing), OpenError::File(_)));

    assert!(setup.database.undo().unwrap());
    assert_eq!(files(&setup.data), ["aduo.db"]);
}

#[test]
fn a_copy_of_an_older_version_is_brought_up_to_date() {
    let mut setup = Setup::new("old-copy");
    let copy = setup.copies.0.join("v1.db");
    let bytes = include_bytes!("../../fixtures/v1.db");
    fs::write(&copy, bytes).unwrap();
    setup.rename_tags("nueva");
    let version = rows(&setup.database.connection, "PRAGMA user_version");

    let backups = setup.backups();
    backups.restore(&mut setup.database, &copy, NOW).unwrap();
    let database = &setup.database.connection;
    assert_eq!(rows(database, "PRAGMA user_version"), version);
    assert!(rows(database, "SELECT 1 FROM tag WHERE name = 'nueva'").is_empty());
    assert_eq!(fs::read(&copy).unwrap(), bytes);
}

#[test]
fn a_copy_replaces_data_that_does_not_open_and_keeps_the_old_file() {
    let setup = Setup::new("unopened");
    let copy = setup.weekly(NOW);
    let old = setup.contents();
    let path = setup.data.database();
    let backups = setup.backups();
    let good = fs::read(&path).unwrap();
    drop(setup.database);

    let mut damaged = vec![good[..5000].to_vec(), good[..10].to_vec(), vec![0; 9000]];
    for at in [3, good.len() / 2] {
        let mut bytes = good.clone();
        bytes[at] ^= 1;
        damaged.push(bytes);
    }
    for (case, bytes) in damaged.iter().enumerate() {
        fs::write(&path, bytes).unwrap();
        fs::write(with_suffix(&path, "-journal"), "old journal").unwrap();
        let database = backups.restore_unopened(&copy, NOW).unwrap();
        assert_eq!(contents(&database.connection), old, "{case}");
        let aside = setup
            .data
            .0
            .join(format!("aduo-unopened-2026-12-01-10000{case}.db"));
        assert_eq!(&fs::read(&aside).unwrap(), bytes, "{case}");
        assert!(!with_suffix(&path, "-journal").exists());
        // SQLite itself discards the journal when it gets to read it.
        let unread = bytes.len() < 4096;
        assert!(!unread || with_suffix(&aside, "-journal").exists());
    }
}

#[test]
fn a_start_during_the_replacement_never_finds_the_database_missing() {
    let setup = Setup::new("never-missing");
    let copy = setup.weekly(NOW);
    let path = setup.data.database();
    let backups = setup.backups();
    drop(setup.database);
    let done = AtomicBool::new(false);
    thread::scope(|scope| {
        let watcher = scope.spawn(|| {
            while !done.load(Relaxed) {
                if !path.exists() {
                    return false;
                }
            }
            true
        });
        let restores: Vec<_> = (0..40)
            .map(|_| {
                flip_a_byte(&path);
                backups.restore_unopened(&copy, NOW).map(drop)
            })
            .collect();
        done.store(true, Relaxed);
        assert!(restores.iter().all(Result::is_ok));
        assert!(watcher.join().unwrap());
    });
}

#[test]
fn a_copy_restores_on_a_mac_without_data_and_the_code_does_the_rest() {
    let setup = Setup::new("new-mac");
    let copy = setup.weekly(NOW);
    let new_mac = Folder::new("new-mac-data");
    let path = new_mac.0.join("not yet/aduo.db");

    let backups = Backups::new(&path, fixture_key(), &setup.copies.0);
    let database = backups.restore_unopened(&copy, NOW).unwrap();
    assert_eq!(contents(&database.connection), setup.contents());
    drop(database);

    let keys = MemoryKeys::default();
    assert!(matches!(open(&path, &keys), Ok(Opening::NeedsRecoveryCode)));
    recover(&path, &keys, &fixture_key()).unwrap();
    assert!(matches!(open(&path, &keys), Ok(Opening::Opened(_))));
}

/// Every page keeps a valid signature, as when the disk loses one write.
fn break_inside(path: &Path) {
    open_checked(path, &fixture_key())
        .unwrap()
        .execute_batch(
            "PRAGMA writable_schema = ON;
            DELETE FROM sqlite_master WHERE name = 'movement_by_day'",
        )
        .unwrap();
}

#[test]
fn data_that_opens_but_is_broken_inside_is_named_and_can_be_replaced() {
    let setup = Setup::new("broken-inside");
    let copy = setup.weekly(NOW);
    let old = setup.contents();
    let backups = setup.backups();
    let path = setup.data.database();
    drop(setup.database);
    break_inside(&path);
    let broken = fs::read(&path).unwrap();

    let later = NOW.saturating_add(7.days());
    let result = error(backups.back_up_if_due(later).made);
    assert!(matches!(result, BackupError::Other(OpenError::Damaged)));
    let mut database = open_with_key(&path, &fixture_key()).unwrap();
    let result = error(backups.restore(&mut database, &copy, NOW));
    assert!(matches!(result, BackupError::Other(OpenError::Damaged)));
    drop(database);

    let database = backups.restore_unopened(&copy, NOW).unwrap();
    assert_eq!(contents(&database.connection), old);
    let aside = path.with_file_name("aduo-unopened-2026-12-01-100000.db");
    assert_eq!(fs::read(aside).unwrap(), broken);
}

#[test]
fn a_copy_that_is_broken_inside_is_refused() {
    let mut setup = Setup::new("copy-broken-inside");
    let copy = setup.weekly(NOW);
    break_inside(&copy);
    let result = error(setup.backups().restore(&mut setup.database, &copy, NOW));
    assert!(matches!(result, BackupError::BadCopy(OpenError::Damaged)));
}

#[test]
fn data_of_a_newer_app_is_never_replaced() {
    let setup = Setup::new("newer-data");
    let copy = setup.weekly(NOW);
    let path = setup.data.database();
    let newer = "PRAGMA user_version = 99";
    setup.database.connection.execute_batch(newer).unwrap();
    let backups = setup.backups();
    drop(setup.database);
    let before = fs::read(&path).unwrap();

    let result = error(backups.restore_unopened(&copy, NOW));
    assert!(matches!(
        result,
        BackupError::Other(OpenError::NewerVersion)
    ));
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn a_damaged_copy_is_reported_even_when_no_other_can_be_made() {
    let setup = Setup::new("report-both");
    let copy = setup.weekly(NOW);
    flip_a_byte(&copy);
    flip_a_byte(&setup.data.database());
    for days in [0, 30] {
        let now = NOW.saturating_add(days.days());
        let result = setup.backups().back_up_if_due(now);
        assert!(result.made.is_err());
        assert_eq!(result.unreadable[0].0.path, copy);
    }
}

#[test]
fn copies_and_restores_at_once_wait_for_each_other() {
    let mut setup = Setup::new("at-once");
    add_tags(&mut setup.database, 1_000);
    let copy = setup.copies.0.join("restored.db");
    fs::rename(setup.weekly(NOW), &copy).unwrap();
    let expected = setup.contents();
    let backups = setup.backups();
    thread::scope(|scope| {
        for worker in 0..3_i64 {
            let backups = &backups;
            scope.spawn(move || {
                for week in 1..6 {
                    let now = NOW.saturating_add((week * 21 + worker * 7).days());
                    backups.back_up_if_due(now).made.unwrap();
                }
            });
        }
        for _ in 0..10 {
            backups.restore(&mut setup.database, &copy, NOW).unwrap();
        }
    });
    assert_eq!(setup.contents(), expected);
    for copy in backups.weekly().unwrap() {
        assert_eq!(contents_of(&copy.path), expected);
    }
}

#[test]
fn data_that_does_open_is_saved_before_it_is_replaced() {
    let mut setup = Setup::new("opens-after-all");
    let copy = setup.weekly(NOW);
    let old = setup.contents();
    setup.rename_tags("nueva");
    let new = setup.contents();
    let backups = setup.backups();
    drop(setup.database);

    let database = backups.restore_unopened(&copy, NOW).unwrap();
    assert_eq!(contents(&database.connection), old);
    let before = &backups.before_restore().unwrap()[0].path;
    assert_eq!(contents_of(before), new);
}

struct SmallDisk {
    image: Folder,
    mounted: PathBuf,
}

impl SmallDisk {
    fn new(name: &str) -> Self {
        let image = Folder::new(&format!("{name}-image"));
        let mounted = image.0.join("disk");
        let file = image.0.join("disk.dmg");
        hdiutil(
            &["create", "-size", "8m", "-fs", "HFS+", "-volname", "aduo"],
            &file,
        );
        let disk = Self { image, mounted };
        let mount = disk.mounted.to_str().unwrap().to_owned();
        hdiutil(&["attach", "-nobrowse", "-mountpoint", &mount], &file);
        disk
    }

    fn leave(&self, free: u64) {
        let ballast = self.mounted.join("ballast");
        let _ = fs::remove_file(&ballast);
        let mut file = fs::File::create(&ballast).unwrap();
        let mut size = 0;
        for block in [64 * 1024, 4096] {
            while std::io::Write::write_all(&mut file, &vec![1; block]).is_ok() {
                size += block as u64;
            }
            file.set_len(size).unwrap();
            std::io::Seek::seek(&mut file, std::io::SeekFrom::Start(size)).unwrap();
        }
        file.set_len(size.saturating_sub(free)).unwrap();
        file.sync_all().unwrap();
    }
}

impl Drop for SmallDisk {
    fn drop(&mut self) {
        let _ = Command::new("hdiutil")
            .args(["detach", "-force", "-quiet"])
            .arg(&self.mounted)
            .status();
        let _ = fs::remove_file(self.image.0.join("disk.dmg"));
    }
}

fn hdiutil(arguments: &[&str], file: &Path) {
    let done = Command::new("hdiutil")
        .args(arguments)
        .arg(file)
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}");
}

#[test]
fn a_full_backup_folder_is_an_error_and_loses_nothing() {
    let mut setup = Setup::new("full");
    add_tags(&mut setup.database, 5_000);
    let disk = SmallDisk::new("full");
    let backups = Backups::new(&setup.data.database(), fixture_key(), &disk.mounted);
    assert!(backups.back_up_if_due(NOW).made.unwrap());
    let good = backups.weekly().unwrap();

    let later = NOW.saturating_add(7.days());
    for free in [0, 40_000, 400_000] {
        disk.leave(free);
        let result = error(backups.back_up_if_due(later).made);
        assert!(matches!(result, BackupError::DiskFull), "{result:?}");
        assert_eq!(backups.weekly().unwrap(), good);
        assert!(!disk.mounted.join("aduo-copy.new").exists());
    }
    assert_eq!(contents_of(&good[0].path), setup.contents());

    setup.rename_tags("sigue");
    fs::remove_file(disk.mounted.join("ballast")).unwrap();
    assert!(backups.back_up_if_due(later).made.unwrap());
}

#[test]
fn a_restore_that_runs_out_of_disk_at_any_point_leaves_the_data_whole() {
    let mut setup = Setup::new("full-restore");
    add_tags(&mut setup.database, 2_000);
    let old = setup.contents();
    let copy = setup.weekly(NOW);
    let size = fs::metadata(&copy).unwrap().len();

    let disk = SmallDisk::new("full-restore");
    let path = disk.mounted.join("aduo.db");
    fs::copy(&copy, &path).unwrap();
    let mut database = open_with_key(&path, &fixture_key()).unwrap();
    rename_tags(&mut database, "nueva");
    let backups = Backups::new(&path, fixture_key(), &setup.copies.0);

    let (mut restored, mut failed_preparing, mut failed_replacing) = (0, 0, 0);
    let steps = 16;
    for step in 0..=steps {
        disk.leave(size * 4 * step / steps);
        match backups.restore(&mut database, &copy, NOW) {
            Ok(_) => {
                restored += 1;
                assert_eq!(contents(&database.connection), old);
                rename_tags(&mut database, "nueva");
            }
            Err(BackupError::DiskFull) => {
                if backups.before_restore().unwrap().is_empty() {
                    failed_preparing += 1;
                } else {
                    failed_replacing += 1;
                }
                assert_eq!(rows(&database.connection, NAMES), [[text("nueva")]]);
            }
            Err(other) => panic!("{other:?}"),
        }
        drop(open_checked(&path, &fixture_key()).unwrap());
        for before in backups.before_restore().unwrap() {
            fs::remove_file(before.path).unwrap();
        }
    }
    assert!(failed_preparing > 0);
    assert!(failed_replacing > 0);
    assert!(restored > 0);
}

const NAMES: &str = "SELECT DISTINCT name FROM tag";

fn text(value: &str) -> Value {
    Value::Text(value.into())
}

const WORKER_FOLDER: &str = "ADUO_TEST_BACKUP_FOLDER";
const WORKER_JOB: &str = "ADUO_TEST_BACKUP_JOB";

#[test]
#[ignore = "only the next tests run it, in another process"]
fn endless_worker() {
    let (Ok(folder), Ok(job)) = (env::var(WORKER_FOLDER), env::var(WORKER_JOB)) else {
        return;
    };
    let folder = PathBuf::from(folder);
    let path = folder.join("aduo.db");
    let backups = Backups::new(&path, fixture_key(), &folder.join("copies"));
    let mut now = env::var("ADUO_TEST_BACKUP_NOW")
        .unwrap()
        .parse::<DateTime>()
        .unwrap();
    loop {
        now = now.saturating_add(7.days());
        match job.as_str() {
            "back up" => drop(backups.back_up_if_due(now).made.unwrap()),
            _ => {
                let mut database = open_with_key(&path, &fixture_key()).unwrap();
                for copy in ["a.db", "b.db"] {
                    let before = backups
                        .restore(&mut database, &folder.join(copy), now)
                        .unwrap();
                    fs::remove_file(before).unwrap();
                }
            }
        }
        fs::write(folder.join("working"), "").unwrap();
    }
}

fn kill_when(folder: &Folder, job: &str, now: DateTime, ready: impl Fn() -> bool) {
    let started = folder.0.join("working");
    let _ = fs::remove_file(&started);
    let mut worker = Command::new(env::current_exe().unwrap())
        .args(["--exact", "tests::backup::endless_worker", "--ignored"])
        .env(WORKER_FOLDER, &folder.0)
        .env(WORKER_JOB, job)
        .env("ADUO_TEST_BACKUP_NOW", now.to_string())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    while !started.exists() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(1));
    }
    while !ready() && Instant::now() < deadline {}
    worker.kill().unwrap();
    worker.wait().unwrap();
    assert!(started.exists());
}

#[test]
fn a_restore_cut_by_a_kill_leaves_one_of_the_two_states_whole() {
    let folder = Folder::new("kill-restore");
    let path = latest_fixture(&folder);
    fs::create_dir(folder.0.join("copies")).unwrap();
    let mut database = open_with_key(&path, &fixture_key()).unwrap();
    fs::copy(&path, folder.0.join("a.db")).unwrap();
    add_tags(&mut database, 2_000);
    drop(database);
    fs::copy(&path, folder.0.join("b.db")).unwrap();
    let states = ["a.db", "b.db"].map(|copy| contents_of(&folder.0.join(copy)));

    let mut cut_while_replacing = 0;
    let journal = folder.0.join("aduo.db-journal");
    for round in 0..14 {
        let wait = Instant::now() + Duration::from_millis(100 + round * 10);
        kill_when(&folder, "restore", NOW, || {
            if round % 2 == 0 {
                journal.exists()
            } else {
                Instant::now() > wait
            }
        });
        cut_while_replacing += u32::from(journal.exists());
        let database = open_with_key(&path, &fixture_key()).unwrap();
        assert!(states.contains(&contents(&database.connection)), "{round}");
    }
    assert!(cut_while_replacing > 0);

    let mut database = open_with_key(&path, &fixture_key()).unwrap();
    let backups = Backups::new(&path, fixture_key(), &folder.0.join("copies"));
    backups
        .restore(&mut database, &folder.0.join("a.db"), NOW)
        .unwrap();
    assert_eq!(contents(&database.connection), states[0]);
    assert!(!folder.0.join("aduo.db.restore").exists());
}

#[test]
fn a_copy_cut_by_a_kill_never_counts_and_the_next_one_works() {
    let folder = Folder::new("kill-copy");
    let path = latest_fixture(&folder);
    fs::create_dir(folder.0.join("copies")).unwrap();
    let mut database = open_with_key(&path, &fixture_key()).unwrap();
    add_tags(&mut database, 8_000);
    let expected = contents(&database.connection);

    let backups = Backups::new(&path, fixture_key(), &folder.0.join("copies"));
    let mut now = NOW;
    let mut cut = 0;
    for round in 0..10 {
        let unfinished = || {
            ["aduo.db.copy", "copies/aduo-copy.new"]
                .iter()
                .any(|file| folder.0.join(file).exists())
        };
        let wait = Instant::now() + Duration::from_millis(100 + round * 10);
        kill_when(&folder, "back up", now, || {
            if round % 2 == 0 {
                unfinished()
            } else {
                Instant::now() > wait
            }
        });
        cut += u32::from(unfinished());
        let copies = backups.weekly().unwrap();
        assert!(!copies.is_empty());
        for copy in &copies {
            drop(open_checked(&copy.path, &fixture_key()).unwrap());
        }
        now = copies[0].taken;
    }
    assert!(cut > 0);

    let later = now.saturating_add(7.days());
    assert!(backups.back_up_if_due(later).made.unwrap());
    assert_eq!(contents_of(&backups.weekly().unwrap()[0].path), expected);
    assert_eq!(fs::read_dir(folder.0.join("copies")).unwrap().count(), 8);
}
