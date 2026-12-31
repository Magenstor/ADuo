use rusqlite::{ErrorCode, types::Value};

use super::{
    migrations::{contents, fixture_key, latest_fixture, rows, tables},
    *,
};
use crate::Database;

fn with_sample(name: &str) -> (Folder, Database) {
    let folder = Folder::new(name);
    let database = open_with_key(&latest_fixture(&folder), &fixture_key()).unwrap();
    (folder, database)
}

fn visible(database: &Database) -> Vec<Vec<Vec<Value>>> {
    let data = &database.connection;
    tables(data)
        .iter()
        .map(|table| {
            let columns = rows(
                data,
                &format!(
                    "SELECT group_concat(name) FROM pragma_table_info('{table}')
                    WHERE name <> 'updated_at'"
                ),
            );
            let Value::Text(columns) = &columns[0][0] else {
                panic!("a table has columns");
            };
            rows(
                data,
                &format!("SELECT {columns} FROM {table} WHERE deleted_at IS NULL ORDER BY id"),
            )
        })
        .collect()
}

fn run(database: &mut Database, sql: &str) -> rusqlite::Result<()> {
    database.write(|change| change.execute_batch(sql))
}

fn count_live(database: &Database, table: &str) -> i64 {
    database
        .read(|data| {
            data.query_row(
                &format!("SELECT count(*) FROM {table} WHERE deleted_at IS NULL"),
                [],
                |row| row.get(0),
            )
        })
        .unwrap_or_else(|error: rusqlite::Error| panic!("{error}"))
}

const NEW_TAG: &str = "INSERT INTO tag (id, name, created_at, updated_at) VALUES
    ('01900000-0000-7000-8000-0000000000aa', 'nueva',
    '2026-12-02T08:00:00.000Z', '2026-12-02T08:00:00.000Z');";

#[test]
fn undo_brings_back_every_table() {
    let (_folder, mut database) = with_sample("undo-tables");
    for table in tables(&database.connection) {
        let before = visible(&database);
        let delete = format!("UPDATE {table} SET deleted_at = '2026-12-02T08:00:00.000Z'");
        run(&mut database, &delete).unwrap();
        assert_eq!(count_live(&database, &table), 0);

        assert!(database.undo().unwrap());
        assert_eq!(visible(&database), before, "{table}");

        let date = "'2020-01-01T08:00:00.000Z'";
        let has_archive =
            format!("SELECT 1 FROM pragma_table_info('{table}') WHERE name = 'archived_at'");
        let archive = if rows(&database.connection, &has_archive).is_empty() {
            String::new()
        } else {
            format!(", archived_at = {date}")
        };
        run(
            &mut database,
            &format!("UPDATE {table} SET created_at = {date}{archive}"),
        )
        .unwrap();
        assert_ne!(visible(&database), before);
        database.undo().unwrap();
        assert_eq!(visible(&database), before, "{table}");
    }
}

#[test]
fn a_write_that_changes_nothing_keeps_the_last_undo() {
    let (_folder, mut database) = with_sample("undo-noop");
    let before = visible(&database);
    run(&mut database, NEW_TAG).unwrap();
    run(
        &mut database,
        "UPDATE tag SET name = 'x' WHERE name = 'missing'",
    )
    .unwrap();

    assert!(database.undo().unwrap());
    assert_eq!(visible(&database), before);
}

#[test]
fn a_database_with_tables_of_sqlite_itself_opens_again() {
    let (folder, mut database) = with_sample("analyze");
    run(&mut database, "ANALYZE").unwrap();
    drop(database);
    open_with_key(&folder.database(), &fixture_key()).unwrap();
}

#[test]
fn a_change_happens_at_the_current_time() {
    let (_folder, mut database) = with_sample("now");
    let close: bool = database
        .write(|change| {
            change.query_row(
                "SELECT abs(julianday('now') - julianday(?1)) * 86400 < 60",
                [change.now()],
                |row| row.get(0),
            )
        })
        .unwrap_or_else(|error: rusqlite::Error| panic!("{error}"));
    assert!(close);
}

#[test]
fn undo_survives_a_reopen_and_marks_its_rows_as_changed() {
    let (folder, mut database) = with_sample("undo-stamps");
    let before = visible(&database);
    run(
        &mut database,
        &format!("{NEW_TAG} UPDATE pot SET initial_cents = 7"),
    )
    .unwrap();
    database.undo().unwrap();
    drop(database);

    let database = open_with_key(&folder.database(), &fixture_key()).unwrap();
    assert_eq!(visible(&database), before);
    let stale = "SELECT id FROM pot WHERE updated_at = '2026-12-01T08:00:00.000Z'
        UNION SELECT id FROM tag WHERE name = 'nueva' AND deleted_at IS NOT updated_at";
    assert!(rows(&database.connection, stale).is_empty());
}

#[test]
fn undo_takes_back_only_the_last_change() {
    let (_folder, mut database) = with_sample("undo-last");
    assert!(!database.undo().unwrap());

    run(&mut database, NEW_TAG).unwrap();
    let before = visible(&database);
    run(&mut database, "UPDATE tag SET name = 'otra'").unwrap();

    assert!(database.undo().unwrap());
    assert_eq!(visible(&database), before);
    assert!(!database.undo().unwrap());
    assert_eq!(visible(&database), before);
}

#[test]
fn undo_restores_any_text_exactly() {
    let (_folder, mut database) = with_sample("undo-text");
    for text in ["it's 'quoted'", "a\0b", "?1 ñ 🧾\n", ""] {
        database
            .write(|change| change.execute("UPDATE movement SET note = ?1", [text]))
            .unwrap();
        let before = visible(&database);
        run(&mut database, "UPDATE movement SET note = 'x'").unwrap();
        database.undo().unwrap();
        assert_eq!(visible(&database), before, "{text:?}");
    }
}

#[test]
fn undo_steps_back_through_rows_that_took_the_place_of_another() {
    let (_folder, mut database) = with_sample("undo-order");
    let before = visible(&database);
    let swap = "
        UPDATE budget SET from_month = '2027-02-01' WHERE from_month = '2027-01-01';
        UPDATE budget SET from_month = '2027-01-01' WHERE from_month = '2026-11-01';
        UPDATE movement_tag SET deleted_at = '2026-12-02T08:00:00.000Z';
        INSERT INTO movement_tag (id, movement_id, tag_id, created_at, updated_at)
        SELECT '01900000-0000-7000-8000-0000000000bb', movement_id, tag_id, created_at, updated_at
        FROM movement_tag;";
    run(&mut database, swap).unwrap();

    assert!(database.undo().unwrap());
    assert_eq!(visible(&database), before);
}

#[test]
fn a_change_that_fails_halfway_saves_nothing_and_keeps_the_last_undo() {
    let (folder, mut database) = with_sample("halfway");
    let first = visible(&database);
    run(&mut database, NEW_TAG).unwrap();
    let before = contents(&database.connection);

    let by_rule = run(
        &mut database,
        "UPDATE pot SET initial_cents = 1; UPDATE movement SET amount_cents = 0",
    );
    assert_eq!(
        by_rule.unwrap_err().sqlite_error_code(),
        Some(ErrorCode::ConstraintViolation)
    );
    assert_eq!(contents(&database.connection), before);

    let by_caller: rusqlite::Result<()> = database.write(|change| {
        change.execute("UPDATE pot SET initial_cents = 1", [])?;
        Err(rusqlite::Error::QueryReturnedNoRows)
    });
    assert!(by_caller.is_err());
    assert_eq!(contents(&database.connection), before);
    let reopened = open_with_key(&folder.database(), &fixture_key()).unwrap();
    assert_eq!(contents(&reopened.connection), before);
    drop(reopened);

    assert!(database.undo().unwrap());
    assert_eq!(visible(&database), first);
}

#[test]
fn a_row_is_never_removed() {
    let (_folder, mut database) = with_sample("keep");
    let before = contents(&database.connection);
    for table in tables(&database.connection) {
        assert!(run(&mut database, &format!("DELETE FROM {table}")).is_err());
        let replace = format!("INSERT OR REPLACE INTO {table} SELECT * FROM {table}");
        assert!(run(&mut database, &replace).is_err(), "{table}");
    }
    assert_eq!(contents(&database.connection), before);
}

#[test]
fn a_read_cannot_write() {
    let (_folder, mut database) = with_sample("read-only");
    let write = "UPDATE pot SET initial_cents = 1";
    let refused = |database: &Database| {
        let error = database.read(|data| data.execute(write, [])).unwrap_err();
        assert_eq!(error.sqlite_error_code(), Some(ErrorCode::ReadOnly));
    };
    refused(&database);
    run(&mut database, write).unwrap();
    refused(&database);
}

#[test]
fn the_undo_notes_stay_out_of_the_disk() {
    let (_folder, database) = with_sample("notes");
    let temporary_tables_in_memory = "SELECT 1 FROM pragma_compile_options
        WHERE compile_options IN ('TEMP_STORE=2', 'TEMP_STORE=3')";
    assert_eq!(
        rows(&database.connection, temporary_tables_in_memory).len(),
        1
    );
    assert_eq!(
        rows(&database.connection, "PRAGMA temp_store"),
        [[Value::Integer(0)]]
    );
}
