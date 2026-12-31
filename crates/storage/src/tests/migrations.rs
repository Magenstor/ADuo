use rusqlite::{ErrorCode, types::Value};

use super::*;
use crate::migrations::{MIGRATIONS, run};

const FIXTURES: &[&[u8]] = &[
    include_bytes!("../../fixtures/v1.db"),
    include_bytes!("../../fixtures/v2.db"),
];

const SAMPLE: &str = include_str!("../../fixtures/v1.sql");

const NEXT: &str = "ALTER TABLE tag ADD COLUMN emoji TEXT; UPDATE tag SET emoji = 'x'";

pub fn fixture_key() -> Key {
    Key::from_bytes(&[7; 32]).unwrap()
}

fn with_next(next: &str) -> Vec<&str> {
    [MIGRATIONS, &[next]].concat()
}

fn migrate(path: &Path, migrations: &[&str]) -> Result<Connection, OpenError> {
    let key = fixture_key();
    let mut database = open_checked(path, &key)?;
    run(&mut database, path, &key, migrations)?;
    Ok(database)
}

pub fn latest_fixture(folder: &Folder) -> PathBuf {
    let path = folder.database();
    fs::write(&path, FIXTURES.last().unwrap()).unwrap();
    path
}

fn in_memory(migrations: &[&str]) -> Connection {
    let database = Connection::open_in_memory().unwrap();
    for migration in migrations {
        database.execute_batch(migration).unwrap();
    }
    database
}

fn with_sample() -> Connection {
    let database = in_memory(MIGRATIONS);
    database.execute_batch(SAMPLE).unwrap();
    database
}

pub fn rows(database: &Connection, sql: &str) -> Vec<Vec<Value>> {
    let mut query = database.prepare(sql).unwrap();
    let columns = query.column_count();
    query
        .query_map([], |row| (0..columns).map(|ix| row.get(ix)).collect())
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn schema(database: &Connection) -> Vec<Vec<Value>> {
    rows(
        database,
        "SELECT type, name, sql FROM sqlite_master ORDER BY type, name",
    )
}

pub fn tables(database: &Connection) -> Vec<String> {
    database
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

pub fn contents(database: &Connection) -> Vec<Vec<Vec<Value>>> {
    let mut contents = vec![rows(database, "PRAGMA user_version"), schema(database)];
    for table in tables(database) {
        contents.push(rows(
            database,
            &format!("SELECT * FROM {table} ORDER BY id"),
        ));
    }
    contents
}

#[test]
fn a_new_database_has_the_latest_schema() {
    let folder = Folder::new("new-schema");
    let Ok(Opening::Created { database, .. }) = open(&folder.database(), &MemoryKeys::default())
    else {
        panic!("it should create the database");
    };
    let database = database.connection;
    assert_eq!(schema(&database), schema(&in_memory(MIGRATIONS)));
    let version = Value::Integer(MIGRATIONS.len().try_into().unwrap());
    assert_eq!(rows(&database, "PRAGMA user_version"), [[version]]);
    assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 1);
}

#[test]
fn every_past_version_opens_with_its_data() {
    assert_eq!(FIXTURES.len(), MIGRATIONS.len(), "run save_a_fixture");
    for (ix, fixture) in FIXTURES.iter().enumerate() {
        let folder = Folder::new(&format!("past-{ix}"));
        let path = folder.database();
        fs::write(&path, fixture).unwrap();

        let before = open_checked(&path, &fixture_key()).unwrap();
        assert_eq!(
            schema(&before),
            schema(&in_memory(&MIGRATIONS[..=ix])),
            "a shipped migration was edited"
        );
        let movements = rows(&before, "SELECT id, amount_cents FROM movement ORDER BY id");
        assert!(!movements.is_empty());
        drop(before);

        let after = open_with_key(&path, &fixture_key()).unwrap().connection;
        assert_eq!(schema(&after), schema(&in_memory(MIGRATIONS)));
        assert_eq!(
            rows(&after, "SELECT id, amount_cents FROM movement ORDER BY id"),
            movements
        );
        assert!(rows(&after, "PRAGMA foreign_key_check").is_empty());
    }
}

/// Run it by hand after you add a migration and its line in `FIXTURES`. If it changes a table, also
/// add a `vN.sql` and use it in `SAMPLE`:
/// `cargo nextest run -p storage --run-ignored only save_a_fixture`.
#[test]
#[ignore = "writes the database of the current version into the repository"]
fn save_a_fixture() {
    let folder = Folder::new("fixture");
    let (path, keys) = (folder.database(), MemoryKeys::default());
    keys.save(&fixture_key()).unwrap();
    let Ok(Opening::Created { database, .. }) = open(&path, &keys) else {
        panic!("it should create the database");
    };
    let database = database.connection;
    database.execute_batch(SAMPLE).unwrap();
    database.close().unwrap();
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let version = MIGRATIONS.len();
    fs::copy(path, fixtures.join(format!("v{version}.db"))).unwrap();
}

#[test]
fn a_migration_first_saves_a_copy_that_opens() {
    let folder = Folder::new("copy");
    let path = latest_fixture(&folder);
    let before = contents(&open_checked(&path, &fixture_key()).unwrap());
    let copy = folder.0.join(format!("aduo.db.v{}", MIGRATIONS.len()));
    fs::write(
        folder.0.join(format!("aduo.db.v{}.new", MIGRATIONS.len())),
        "half",
    )
    .unwrap();

    let migrated = migrate(&path, &with_next(NEXT)).unwrap();
    assert_eq!(rows(&migrated, "SELECT emoji FROM tag").len(), 1);
    assert_eq!(
        contents(&open_checked(&copy, &fixture_key()).unwrap()),
        before
    );
    assert!(!contains(&fs::read(&copy).unwrap(), "Mercado"));
    assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 2);
}

#[test]
fn several_starts_at_once_migrate_once() {
    for round in 0..10 {
        let folder = Folder::new(&format!("migrate-at-once-{round}"));
        let path = latest_fixture(&folder);
        thread::scope(|scope| {
            let starts: Vec<_> = (0..6)
                .map(|_| scope.spawn(|| migrate(&path, &with_next(NEXT)).map(drop)))
                .collect();
            for start in starts {
                start.join().unwrap().unwrap();
            }
        });
    }
}

#[test]
fn a_migration_can_replace_a_table_that_others_point_to() {
    let folder = Folder::new("replace");
    let path = latest_fixture(&folder);
    let replace = "CREATE TABLE new_pot AS SELECT * FROM pot; DROP TABLE pot;
        CREATE TABLE pot (id TEXT PRIMARY KEY, name TEXT) STRICT;
        INSERT INTO pot SELECT id, name FROM new_pot; DROP TABLE new_pot";
    let database = migrate(&path, &with_next(replace)).unwrap();
    assert!(database.execute("DELETE FROM pot", []).is_err());
    drop(database);

    let folder = Folder::new("replace-badly");
    let path = latest_fixture(&folder);
    let before = fs::read(&path).unwrap();
    failure(migrate(&path, &with_next("DELETE FROM pot")));
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn the_journal_of_an_older_copy_does_not_reach_the_new_one() {
    let folder = Folder::new("old-journal");
    let path = latest_fixture(&folder);
    let journal = folder
        .0
        .join(format!("aduo.db.v{}-journal", MIGRATIONS.len()));
    fs::write(&journal, "old").unwrap();
    migrate(&path, &with_next(NEXT)).unwrap();
    assert!(!journal.exists());
}

#[test]
fn a_migration_that_fails_changes_nothing() {
    let folder = Folder::new("fails");
    let path = latest_fixture(&folder);
    let before = fs::read(&path).unwrap();

    let broken = format!("{NEXT}; DELETE FROM movement_tag; INSERT INTO missing VALUES (1)");
    failure(migrate(&path, &with_next(&broken)));
    assert_eq!(fs::read(&path).unwrap(), before);

    let two = [MIGRATIONS, &[NEXT, "not sql"]].concat();
    failure(migrate(&path, &two));
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn without_a_copy_there_is_no_migration() {
    let folder = Folder::new("no-copy");
    let path = latest_fixture(&folder);
    let before = fs::read(&path).unwrap();
    let in_the_way = folder.0.join(format!("aduo.db.v{}", MIGRATIONS.len()));
    fs::create_dir_all(in_the_way.join("full")).unwrap();

    assert!(matches!(
        failure(migrate(&path, &with_next(NEXT))),
        OpenError::File(_)
    ));
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn an_old_app_leaves_a_newer_database_alone() {
    let folder = Folder::new("newer");
    let path = latest_fixture(&folder);
    drop(migrate(&path, &with_next(NEXT)).unwrap());
    let newer = fs::read(&path).unwrap();
    let files = fs::read_dir(&folder.0).unwrap().count();

    let keys = MemoryKeys::default();
    keys.save(&fixture_key()).unwrap();
    assert!(matches!(open(&path, &keys), Err(OpenError::NewerVersion)));
    assert_eq!(fs::read(&path).unwrap(), newer);
    assert_eq!(fs::read_dir(&folder.0).unwrap().count(), files);
}

const MIGRATION_FOLDER: &str = "ADUO_TEST_MIGRATION_FOLDER";

#[test]
#[ignore = "only the next test runs it, in another process"]
fn unfinished_migration() {
    let Ok(folder) = env::var(MIGRATION_FOLDER) else {
        return;
    };
    let endless = "PRAGMA cache_size = 1; DROP TABLE movement_tag; CREATE TABLE junk (n);
        WITH RECURSIVE n (n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM n)
        INSERT INTO junk SELECT n FROM n";
    let _ = migrate(&Path::new(&folder).join("aduo.db"), &with_next(endless));
}

#[test]
fn a_migration_cut_by_a_kill_leaves_the_data_as_it_was() {
    let folder = Folder::new("kill-migration");
    let path = latest_fixture(&folder);
    let size = fs::metadata(&path).unwrap().len();
    let before = contents(&open_checked(&path, &fixture_key()).unwrap());

    let mut migration = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "tests::migrations::unfinished_migration",
            "--ignored",
        ])
        .env(MIGRATION_FOLDER, &folder.0)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    while fs::metadata(&path).unwrap().len() < size * 2 && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    migration.kill().unwrap();
    migration.wait().unwrap();
    assert!(fs::metadata(&path).unwrap().len() >= size * 2);
    assert!(folder.0.join("aduo.db-journal").exists());

    assert_eq!(
        contents(&open_with_key(&path, &fixture_key()).unwrap().connection),
        before
    );
    assert!(migrate(&path, &with_next(NEXT)).is_ok());
}

#[test]
fn every_table_is_ready_to_sync() {
    let database = with_sample();
    let expected = [
        "account",
        "budget",
        "category",
        "category_rule",
        "movement",
        "movement_tag",
        "person",
        "pot",
        "recurring_charge",
        "salary_split",
        "setting",
        "tag",
    ];
    assert_eq!(tables(&database), expected);

    for table in expected {
        let id = rows(
            &database,
            &format!("SELECT name, type FROM pragma_table_info('{table}') WHERE pk > 0"),
        );
        assert_eq!(id, [["id", "TEXT"].map(|text| Value::Text(text.into()))]);
        assert!(!rows(&database, &format!("SELECT * FROM {table}")).is_empty());

        let refuses = |change: &str| {
            let error = database
                .execute(&format!("UPDATE {table} SET {change}"), [])
                .unwrap_err();
            assert_eq!(
                error.sqlite_error_code(),
                Some(ErrorCode::ConstraintViolation),
                "{table}: {change}"
            );
        };
        refuses("id = 1");
        refuses("id = NULL");
        refuses("id = '01900000-0000-4000-8000-000000000001'");
        refuses("id = '01900000-0000-7000-8000-00000000000A'");
        refuses("id = '--------------7----8----------------'");
        for column in ["created_at", "updated_at"] {
            refuses(&format!("{column} = NULL"));
        }
        for column in ["created_at", "updated_at", "deleted_at"] {
            refuses(&format!("{column} = '2026-12-01 08:00:00'"));
            refuses(&format!("{column} = '2026-12-01T08:00:00.000+01:00'"));
            refuses(&format!("{column} = '2026-02-30T08:00:00.000Z'"));
        }
        let now = "'2026-12-02T09:30:00.123Z'";
        let deleted = database.execute(&format!("UPDATE {table} SET deleted_at = {now}"), []);
        assert!(deleted.is_ok(), "{table}");
    }
}

#[test]
fn no_column_holds_a_balance_or_a_counter() {
    let database = in_memory(MIGRATIONS);
    for table in tables(&database) {
        let columns = rows(
            &database,
            &format!("SELECT name FROM pragma_table_info('{table}')"),
        );
        for column in columns {
            let [Value::Text(name)] = column.as_slice() else {
                panic!("a column has a name");
            };
            assert!(
                !name.contains("balance") && !name.contains("total"),
                "{table}.{name}"
            );
        }
    }
    let counters = "SELECT 1 FROM sqlite_master WHERE sql LIKE '%AUTOINCREMENT%'";
    assert!(rows(&database, counters).is_empty());
}

#[test]
fn a_movement_only_holds_the_data_of_its_kind() {
    let database = with_sample();
    let refuses = |kind: &str, change: &str| {
        let error = database
            .execute(
                &format!("UPDATE movement SET {change} WHERE kind = '{kind}'"),
                [],
            )
            .expect_err(&format!("{kind}: {change}"));
        assert_eq!(
            error.sqlite_error_code(),
            Some(ErrorCode::ConstraintViolation),
            "{kind}: {change}"
        );
    };
    let pot = "(SELECT id FROM pot ORDER BY id DESC)";
    let category = "(SELECT id FROM category)";
    let person = "(SELECT id FROM person)";
    let charge = "recurring_charge_id = (SELECT id FROM recurring_charge)";

    for kind in ["expense", "income", "transfer", "repayment"] {
        refuses(kind, "amount_cents = 0");
        refuses(kind, "amount_cents = -1");
    }
    refuses("adjustment", "amount_cents = 0");
    refuses("adjustment", "kind = 'other', amount_cents = 1");
    refuses("transfer", "to_pot_id = NULL");
    refuses("transfer", "to_pot_id = pot_id");
    for kind in ["expense", "income", "adjustment", "repayment"] {
        refuses(kind, "kind = 'other'");
        refuses(kind, "date = '2026-02-30'");
        refuses(kind, "pot_id = '01900000-0000-7000-8000-ffffffffffff'");
    }
    refuses("adjustment", &format!("to_pot_id = {pot}"));
    for kind in ["expense", "income"] {
        refuses(kind, "concept = NULL");
        refuses(kind, "concept = ''");
        refuses(kind, "direction = 'paid'");
    }
    for kind in ["income", "transfer", "adjustment", "repayment"] {
        refuses(kind, &format!("category_id = {category}"));
        refuses(kind, "owed_cents = 1");
        refuses(kind, &format!("{charge}, charge_date = date"));
    }
    for kind in ["transfer", "adjustment", "repayment"] {
        refuses(kind, "concept = 'x'");
    }
    for kind in ["income", "transfer", "adjustment"] {
        refuses(kind, &format!("person_id = {person}"));
    }
    refuses(
        "expense",
        &format!("person_id = {person}, owed_cents = NULL"),
    );
    refuses("expense", "person_id = NULL, owed_cents = 1");
    refuses("expense", &format!("person_id = {person}, owed_cents = 0"));
    refuses(
        "expense",
        &format!("person_id = {person}, owed_cents = amount_cents + 1"),
    );
    refuses("expense", &format!("{charge}, charge_date = NULL"));
    refuses("repayment", "person_id = NULL");
    refuses("repayment", "direction = NULL");
    refuses("repayment", "direction = 'other'");
}

#[test]
fn a_charge_is_registered_once_unless_it_was_deleted() {
    let database = with_sample();
    let again = "INSERT INTO movement
        SELECT '01900000-0000-7000-8000-ffffffffffff', kind, date, note, amount_cents, pot_id,
            to_pot_id, concept, category_id, person_id, owed_cents, direction, recurring_charge_id,
            charge_date, created_at, updated_at, deleted_at
        FROM movement WHERE recurring_charge_id IS NOT NULL";
    assert!(database.execute(again, []).is_err());
    database
        .execute("UPDATE movement SET deleted_at = updated_at", [])
        .unwrap();
    let again = again.replace("updated_at, deleted_at", "updated_at, NULL");
    assert_eq!(database.execute(&again, []).unwrap(), 1);
}

#[test]
fn an_opened_database_refuses_a_row_that_points_nowhere() {
    let folder = Folder::new("foreign-keys");
    let path = latest_fixture(&folder);
    let mut database = open_with_key(&path, &fixture_key()).unwrap();
    let error = database
        .write(|change| {
            change.execute(
                "UPDATE movement SET pot_id = '01900000-0000-7000-8000-ffffffffffff'",
                [],
            )
        })
        .unwrap_err();
    assert_eq!(
        error.sqlite_error_code(),
        Some(ErrorCode::ConstraintViolation)
    );
}
