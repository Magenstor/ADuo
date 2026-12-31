use std::{
    collections::HashMap,
    env, fs,
    path::PathBuf,
    process,
    sync::Mutex,
    time::{Duration, Instant},
};

use jiff::civil::date;
use proptest::prelude::*;
use storage::{Backups, Database, Key, KeyStore, KeychainUnavailable, Opening, open};

use super::*;
use crate::{model, sample};

const TODAY: Date = date(2026, 12, 25);
const ALWAYS: RangeInclusive<Date> = Date::MIN..=Date::MAX;

#[derive(Default)]
struct MemoryKeys(Mutex<Option<Key>>);

impl KeyStore for MemoryKeys {
    fn load(&self) -> Result<Option<Key>, KeychainUnavailable> {
        Ok(self.0.lock().unwrap().clone())
    }

    fn save(&self, key: &Key) -> Result<(), KeychainUnavailable> {
        *self.0.lock().unwrap() = Some(key.clone());
        Ok(())
    }
}

struct Ledger {
    folder: PathBuf,
    database: Database,
    keys: MemoryKeys,
}

impl Drop for Ledger {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

impl Ledger {
    fn with_sample(count: u32) -> Self {
        let folder =
            env::temp_dir().join(format!("aduo-ledger-{}-{}", process::id(), Uuid::now_v7()));
        let keys = MemoryKeys::default();
        let Ok(Opening::Created { mut database, .. }) = open(&folder.join("aduo.db"), &keys) else {
            panic!("it should create the database");
        };
        database
            .write(|change| sample::fill(change, TODAY, count))
            .unwrap();
        Self {
            folder,
            database,
            keys,
        }
    }

    fn read<T>(&self, query: impl FnOnce(&Connection) -> Result<T, StoreError>) -> T {
        self.database.read(query).unwrap()
    }

    fn ids(&self, table: &str) -> Vec<Uuid> {
        self.read(|data| {
            data.prepare(&format!("SELECT id FROM {table} ORDER BY id"))?
                .query_and_then([], |row| id(row, "id"))?
                .collect()
        })
    }

    fn movements(&self) -> Vec<Movement> {
        self.read(|data| movements(data, &ALWAYS, 0, u32::MAX))
    }

    fn sql(&mut self, sql: &str) {
        let done: Result<(), StoreError> =
            self.database.write(|change| Ok(change.execute_batch(sql)?));
        done.unwrap();
    }

    fn figures(&self, day: Date, period: &RangeInclusive<Date>) -> Figures {
        self.read(|data| {
            Ok(Figures {
                pots: pot_balances(data, day)?,
                accounts: account_balances(data, day)?,
                spending: spending(data, period)?,
                income: income(data, period)?,
                by_category: spending_by_category(data, period)?.into_iter().collect(),
            })
        })
    }

    fn figures_of_the_model(&self, day: Date, period: &RangeInclusive<Date>) -> Figures {
        let (accounts, pots, movements) = (self.read(accounts), self.read(pots), self.movements());
        let mut by_category: HashMap<_, Vec<_>> = HashMap::new();
        for movement in movements.iter().filter(|it| period.contains(&it.date)) {
            if let MovementKind::Expense(expense) = &movement.kind {
                by_category
                    .entry(expense.category)
                    .or_default()
                    .push(movement);
            }
        }
        Figures {
            pots: pots
                .iter()
                .map(|pot| (pot.id, pot.balance_on(day, &movements).unwrap()))
                .collect(),
            accounts: accounts
                .iter()
                .map(|it| (it.id, it.balance_on(day, &pots, &movements).unwrap()))
                .collect(),
            spending: model::spending(period, &movements).unwrap(),
            income: model::income(period, &movements).unwrap(),
            by_category: by_category
                .into_iter()
                .map(|(category, own)| (category, model::spending(&ALWAYS, own).unwrap()))
                .collect(),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Figures {
    pots: Vec<(PotId, Money)>,
    accounts: Vec<(AccountId, Money)>,
    spending: Money,
    income: Money,
    by_category: HashMap<Option<CategoryId>, Money>,
}

#[derive(Clone, Debug)]
enum Step {
    Add(Draft),
    Edit { nth_live: usize, draft: Draft },
    Delete { nth_live: usize },
    SetInitial { pot: usize, cents: i64 },
}

#[derive(Clone, Debug)]
struct Draft {
    kind: u8,
    pot: usize,
    other: usize,
    cents: i64,
    owed: i64,
    day: i8,
    tags: Vec<usize>,
}

fn draft() -> impl Strategy<Value = Draft> {
    (
        0..7_u8,
        0..5_usize,
        1..5_usize,
        (1..=1_000_000_i64).prop_flat_map(|cents| (Just(cents), 1..=cents)),
        1..=28_i8,
        prop::collection::vec(0..4_usize, 0..4),
    )
        .prop_map(|(kind, pot, other, (cents, owed), day, tags)| Draft {
            kind,
            pot,
            other,
            cents,
            owed,
            day,
            tags,
        })
}

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        3 => draft().prop_map(Step::Add),
        3 => (any::<usize>(), draft()).prop_map(|(nth_live, draft)| Step::Edit { nth_live, draft }),
        2 => any::<usize>().prop_map(|nth_live| Step::Delete { nth_live }),
        1 => (0..5_usize, -1_000_000..1_000_000_i64)
            .prop_map(|(pot, cents)| Step::SetInitial { pot, cents }),
    ]
}

fn changes() -> impl Strategy<Value = Vec<Vec<Step>>> {
    prop::collection::vec(prop::collection::vec(step(), 1..6), 1..5)
}

struct Ids {
    pots: Vec<Uuid>,
    categories: Vec<Uuid>,
    tags: Vec<Uuid>,
    people: Vec<Uuid>,
}

impl Ids {
    fn of(ledger: &Ledger) -> Self {
        Self {
            pots: ledger.ids("pot"),
            categories: ledger.ids("category"),
            tags: ledger.ids("tag"),
            people: ledger.ids("person"),
        }
    }

    fn movement(&self, id: MovementId, draft: &Draft) -> Movement {
        let amount = |cents| Amount::new(Money::from_cents(cents)).unwrap();
        let pot = PotId(self.pots[draft.pot]);
        let other = PotId(self.pots[(draft.pot + draft.other) % self.pots.len()]);
        let person = PersonId(self.people[draft.other % self.people.len()]);
        let mut tags: Vec<_> = draft.tags.iter().map(|at| TagId(self.tags[*at])).collect();
        let mut seen = Vec::new();
        tags.retain(|tag| {
            !seen.contains(tag) && {
                seen.push(*tag);
                true
            }
        });
        let whole = amount(draft.cents);
        let expense = |category, cost| {
            MovementKind::Expense(Expense {
                pot,
                concept: "Mercado".into(),
                category,
                tags: tags.clone(),
                cost,
            })
        };
        let repayment = |direction| {
            MovementKind::Repayment(Repayment {
                pot,
                person,
                amount: whole,
                direction,
            })
        };
        let kind = match draft.kind {
            0 => expense(
                Some(CategoryId(self.categories[draft.other])),
                Cost::own(whole),
            ),
            1 => {
                let share = OwedShare {
                    person,
                    amount: amount(draft.owed),
                };
                expense(None, Cost::shared(whole, share).unwrap())
            }
            2 => MovementKind::Income(Income {
                pot,
                concept: "Nómina".into(),
                tags,
                amount: whole,
            }),
            3 => MovementKind::Transfer(Transfer::new(pot, other, whole).unwrap()),
            4 => {
                let change = Money::from_cents(draft.cents - 500_001);
                let change = if change == Money::default() {
                    whole.money()
                } else {
                    change
                };
                MovementKind::Adjustment(Adjustment::new(pot, change).unwrap())
            }
            5 => repayment(Direction::Received),
            _ => repayment(Direction::Paid),
        };
        Movement {
            id,
            date: date(2026, 12, draft.day),
            note: String::new(),
            kind,
        }
    }
}

fn apply(change: &Change, ids: &Ids, steps: &[Step]) -> Result<(), StoreError> {
    for step in steps {
        let live = movements(change, &ALWAYS, 0, u32::MAX)?;
        let at = |at: usize| live.get(at % live.len().max(1)).map(|movement| movement.id);
        match step {
            Step::Add(draft) => {
                save_movement(change, &ids.movement(MovementId(Uuid::now_v7()), draft))?;
            }
            Step::Edit { nth_live, draft } => {
                if let Some(id) = at(*nth_live) {
                    save_movement(change, &ids.movement(id, draft))?;
                }
            }
            Step::Delete { nth_live } => {
                if let Some(id) = at(*nth_live) {
                    delete_movement(change, id)?;
                }
            }
            Step::SetInitial { pot, cents } => {
                change.execute(
                    "UPDATE pot SET initial_cents = ?1, updated_at = ?2 WHERE id = ?3",
                    params![cents, change.now(), ids.pots[*pot].to_string()],
                )?;
            }
        }
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn undo_gives_back_the_exact_figures_and_they_match_the_model(
        changes in changes(), first in 1..=28_i8, last in 1..=28_i8, day in 1..=28_i8,
    ) {
        let mut ledger = Ledger::with_sample(30);
        let ids = Ids::of(&ledger);
        let (day, period) = (date(2026, 12, day), date(2026, 12, first)..=date(2026, 12, last));

        for steps in &changes {
            let before = (ledger.figures(day, &period), ledger.read(pots), ledger.movements());

            ledger.database.write(|change| apply(change, &ids, steps)).unwrap();
            let after = (ledger.figures(day, &period), ledger.read(pots), ledger.movements());
            prop_assert_eq!(&after.0, &ledger.figures_of_the_model(day, &period));

            prop_assert!(ledger.database.undo().unwrap());
            let undone = (ledger.figures(day, &period), ledger.read(pots), ledger.movements());
            prop_assert_eq!(undone, before);

            ledger.database.write(|change| apply(change, &ids, steps)).unwrap();
        }
    }

    #[test]
    fn a_change_that_fails_after_any_step_saves_nothing(
        steps in prop::collection::vec(step(), 1..6),
    ) {
        let mut ledger = Ledger::with_sample(30);
        let ids = Ids::of(&ledger);
        let before = (ledger.figures(TODAY, &ALWAYS), ledger.movements());

        let failed: Result<(), StoreError> = ledger.database.write(|change| {
            apply(change, &ids, &steps)?;
            delete_movement(change, MovementId(Uuid::now_v7()))
        });

        prop_assert_eq!(failed, Err(StoreError::NoMovement));
        prop_assert_eq!((ledger.figures(TODAY, &ALWAYS), ledger.movements()), before);
    }

    #[test]
    fn a_movement_reads_back_as_it_was_saved(first in draft(), second in draft()) {
        let mut ledger = Ledger::with_sample(0);
        let ids = Ids::of(&ledger);
        let id = MovementId(Uuid::now_v7());
        let mut saved = ids.movement(id, &first);
        saved.note = "it's 5 €\n".into();
        ledger.database.write(|change| save_movement(change, &saved)).unwrap();
        prop_assert_eq!(ledger.movements(), [saved]);

        let edited = ids.movement(id, &second);
        ledger.database.write(|change| save_movement(change, &edited)).unwrap();
        let mut read = ledger.movements();
        for movement in &mut read {
            sort_tags(movement);
        }
        let mut edited = edited;
        sort_tags(&mut edited);
        prop_assert_eq!(read, [edited]);
    }
}

fn sort_tags(movement: &mut Movement) {
    if let MovementKind::Expense(Expense { tags, .. }) | MovementKind::Income(Income { tags, .. }) =
        &mut movement.kind
    {
        tags.sort_by_key(|tag| tag.0);
    }
}

#[test]
fn the_sample_has_every_kind_of_movement_and_matches_the_model() {
    let ledger = Ledger::with_sample(500);
    let movements = ledger.movements();
    assert_eq!(movements.len(), 500);
    let kinds: std::collections::HashSet<_> = movements
        .iter()
        .map(|movement| std::mem::discriminant(&movement.kind))
        .collect();
    assert_eq!(kinds.len(), 5);
    let december = date(2026, 12, 1)..=date(2026, 12, 31);
    for day in [date(2026, 11, 30), TODAY] {
        assert_eq!(
            ledger.figures(day, &december),
            ledger.figures_of_the_model(day, &december)
        );
    }
}

#[test]
fn deleted_data_shows_up_nowhere() {
    let mut ledger = Ledger::with_sample(200);
    let first = ledger.movements()[0].id;
    ledger
        .database
        .write(|change| delete_movement(change, first))
        .unwrap();
    assert!(
        ledger
            .movements()
            .iter()
            .all(|movement| movement.id != first)
    );
    assert_eq!(
        ledger.figures(TODAY, &ALWAYS),
        ledger.figures_of_the_model(TODAY, &ALWAYS)
    );

    let now = "'2026-12-25T08:00:00.000Z'";
    ledger.sql(&format!(
        "UPDATE tag SET deleted_at = {now}; UPDATE category SET deleted_at = {now}"
    ));
    for movement in ledger.movements() {
        if let MovementKind::Expense(expense) = movement.kind {
            assert_eq!((expense.category, expense.tags), (None, Vec::new()));
        }
    }
    let by_category = ledger.figures(TODAY, &ALWAYS).by_category;
    assert_eq!(by_category.into_keys().collect::<Vec<_>>(), [None]);

    ledger.sql(&format!("UPDATE movement SET deleted_at = {now}"));
    let initials: Vec<_> = ledger
        .read(pots)
        .iter()
        .map(|pot| (pot.id, pot.initial))
        .collect();
    let empty = ledger.figures(TODAY, &ALWAYS);
    assert_eq!(empty.pots, initials);
    assert_eq!((empty.spending, empty.income), Default::default());
    assert!(empty.by_category.is_empty());

    ledger.sql(&format!("UPDATE pot SET deleted_at = {now}"));
    let empty = ledger.figures(TODAY, &ALWAYS);
    assert!(ledger.read(pots).is_empty() && empty.pots.is_empty());
    assert!(
        empty
            .accounts
            .iter()
            .all(|(_, balance)| *balance == Money::default())
    );

    ledger.sql(&format!("UPDATE account SET deleted_at = {now}"));
    assert!(ledger.read(accounts).is_empty());
    assert!(ledger.figures(TODAY, &ALWAYS).accounts.is_empty());
}

#[test]
fn a_deleted_movement_cannot_be_saved_or_deleted_again() {
    let mut ledger = Ledger::with_sample(1);
    let movement = ledger.movements().remove(0);
    ledger
        .database
        .write(|change| delete_movement(change, movement.id))
        .unwrap();

    let save = ledger
        .database
        .write(|change| save_movement(change, &movement));
    assert_eq!(save, Err(StoreError::NoMovement));
    let delete = ledger
        .database
        .write(|change| delete_movement(change, movement.id));
    assert_eq!(delete, Err(StoreError::NoMovement));

    assert!(ledger.database.undo().unwrap());
    assert_eq!(ledger.movements(), [movement]);
}

#[test]
fn a_movement_cannot_use_deleted_data() {
    for table in ["pot", "category", "tag", "person"] {
        let mut ledger = Ledger::with_sample(200);
        let movements: Vec<_> = ledger.movements();
        let uses_table = |movement: &&Movement| match &movement.kind {
            MovementKind::Expense(it) => {
                it.category.is_some() && !it.tags.is_empty() && it.cost.share().is_some()
            }
            _ => false,
        };
        let movement = movements.iter().find(uses_table).unwrap();
        ledger.sql(&format!(
            "UPDATE {table} SET deleted_at = '2026-12-25T08:00:00.000Z'"
        ));
        let copy = Movement {
            id: MovementId(Uuid::now_v7()),
            ..movement.clone()
        };
        let saved = ledger.database.write(|change| save_movement(change, &copy));
        assert_eq!(saved, Err(StoreError::UsesDeleted), "{table}");
    }

    let mut ledger = Ledger::with_sample(0);
    let ids = Ids::of(&ledger);
    let transfer = ids.movement(
        MovementId(Uuid::now_v7()),
        &Draft {
            kind: 3,
            pot: 0,
            other: 1,
            cents: 100,
            owed: 1,
            day: 1,
            tags: vec![],
        },
    );
    ledger.sql(&format!(
        "UPDATE pot SET deleted_at = '2026-12-25T08:00:00.000Z' WHERE id = '{}'",
        ids.pots[1]
    ));
    let saved = ledger
        .database
        .write(|change| save_movement(change, &transfer));
    assert_eq!(saved, Err(StoreError::UsesDeleted));
}

#[test]
fn every_write_stamps_the_rows_it_touches() {
    let mut ledger = Ledger::with_sample(0);
    let ids = Ids::of(&ledger);
    let id = MovementId(Uuid::now_v7());
    let draft = |tags| Draft {
        kind: 0,
        pot: 0,
        other: 1,
        cents: 100,
        owed: 1,
        day: 1,
        tags,
    };
    let old = "2026-12-01T08:00:00.000Z";
    let stamps = |ledger: &Ledger, table: &str| -> Vec<(String, String)> {
        ledger.read(|data| {
            Ok(data
                .prepare(&format!("SELECT created_at, updated_at FROM {table}"))?
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<Result<_, _>>()?)
        })
    };
    let age = format!(
        "UPDATE movement SET created_at = '{old}', updated_at = '{old}';
        UPDATE movement_tag SET created_at = '{old}', updated_at = '{old}'"
    );
    let assert_stamped = |ledger: &Ledger, table: &str| {
        let [(created, updated)] = &stamps(ledger, table)[..] else {
            panic!("one row in {table}");
        };
        assert_eq!(created, old, "{table}");
        assert_ne!(updated, old, "{table}");
    };

    let tagged = ids.movement(id, &draft(vec![0]));
    ledger
        .database
        .write(|change| save_movement(change, &tagged))
        .unwrap();
    ledger.sql(&age);
    let untagged = ids.movement(id, &draft(vec![]));
    ledger
        .database
        .write(|change| save_movement(change, &untagged))
        .unwrap();
    assert_stamped(&ledger, "movement");
    assert_stamped(&ledger, "movement_tag");

    ledger.sql(&age);
    ledger
        .database
        .write(|change| delete_movement(change, id))
        .unwrap();
    assert_stamped(&ledger, "movement");
}

#[test]
fn lists_come_in_the_order_of_the_screen() {
    let mut ledger = Ledger::with_sample(200);
    let movements = ledger.movements();
    assert!(movements.is_sorted_by(|a, b| (a.date, a.id.0) > (b.date, b.id.0)));
    let by_category = ledger.read(|data| spending_by_category(data, &ALWAYS));
    assert!(by_category.is_sorted_by(|a, b| a.1 >= b.1));

    let mut pot_ids: Vec<_> = ledger.read(pots).iter().map(|pot| pot.id).collect();
    let mut account_ids: Vec<_> = ledger.read(accounts).iter().map(|it| it.id).collect();
    ledger.sql("UPDATE pot SET position = -position; UPDATE account SET position = 0");
    for (position, id) in (1..).zip(account_ids.iter().rev()) {
        ledger.sql(&format!(
            "UPDATE account SET position = {position} WHERE id = '{}'",
            id.0
        ));
    }
    pot_ids.reverse();
    account_ids.reverse();
    let figures = ledger.figures(TODAY, &ALWAYS);
    assert!(
        ledger
            .read(pots)
            .iter()
            .map(|pot| pot.id)
            .eq(pot_ids.clone())
    );
    assert!(figures.pots.iter().map(|(id, _)| *id).eq(pot_ids));
    assert!(
        ledger
            .read(accounts)
            .iter()
            .map(|it| it.id)
            .eq(account_ids.clone())
    );
    assert!(figures.accounts.iter().map(|(id, _)| *id).eq(account_ids));
}

#[test]
fn a_repeated_tag_is_saved_once() {
    let mut ledger = Ledger::with_sample(0);
    let ids = Ids::of(&ledger);
    let tag = TagId(ids.tags[0]);
    let mut movement = ids.movement(
        MovementId(Uuid::now_v7()),
        &Draft {
            kind: 0,
            pot: 0,
            other: 1,
            cents: 100,
            owed: 1,
            day: 1,
            tags: vec![],
        },
    );
    if let MovementKind::Expense(expense) = &mut movement.kind {
        expense.tags = vec![tag, tag];
    }
    ledger
        .database
        .write(|change| save_movement(change, &movement))
        .unwrap();
    let MovementKind::Expense(expense) = ledger.movements().remove(0).kind else {
        panic!("it is an expense");
    };
    assert_eq!(expense.tags, [tag]);
}

#[test]
fn pages_cover_the_period_once_from_the_newest_day() {
    let ledger = Ledger::with_sample(100);
    let period = date(2026, 12, 19)..=date(2026, 12, 24);
    let expected: Vec<_> = ledger
        .movements()
        .into_iter()
        .filter(|movement| period.contains(&movement.date))
        .collect();
    assert_eq!(expected.len(), 14 * 6);
    assert!(expected.is_sorted_by(|a, b| a.date >= b.date));

    let pages: Vec<_> = (0..5)
        .flat_map(|page| ledger.read(|data| movements(data, &period, page * 20, 20)))
        .collect();
    assert_eq!(pages, expected);
}

#[test]
fn a_sum_that_does_not_fit_is_an_error() {
    let mut ledger = Ledger::with_sample(0);
    let ids = Ids::of(&ledger);
    let income = |day| {
        let draft = Draft {
            kind: 2,
            pot: 0,
            other: 1,
            cents: i64::MAX,
            owed: 1,
            day,
            tags: vec![],
        };
        ids.movement(MovementId(Uuid::now_v7()), &draft)
    };
    ledger
        .database
        .write(|change| {
            save_movement(change, &income(1))?;
            save_movement(change, &income(2))
        })
        .unwrap();

    let overflow = StoreError::Overflow(Overflow);
    let total = ledger.database.read(|data| super::income(data, &ALWAYS));
    assert_eq!(total, Err(overflow));
    let balances = ledger.database.read(|data| pot_balances(data, TODAY));
    assert_eq!(balances, Err(overflow));
}

#[test]
#[ignore = "measures a release build by hand"]
#[expect(clippy::print_stdout, reason = "the figures are the result")]
fn every_screen_query_is_fast_with_50_000_movements() {
    const RUNS: usize = 11;
    let mut ledger = Ledger::with_sample(50_000);
    let path = ledger.folder.join("aduo.db");
    println!("file: {} KB", fs::metadata(&path).unwrap().len() / 1024);
    let month = date(2026, 12, 1)..=date(2026, 12, 31);
    let ids = Ids::of(&ledger);
    let draft = Draft {
        kind: 0,
        pot: 0,
        other: 1,
        cents: 1_250,
        owed: 1,
        day: 25,
        tags: vec![0],
    };

    let mut slowest = Duration::ZERO;
    let mut report = |name: &str, mut times: Vec<Duration>| {
        let first = times[0];
        times.sort();
        let (median, worst) = (times[RUNS / 2], times[RUNS - 1]);
        slowest = slowest.max(worst);
        println!("{name:<38} first {first:>10.2?}  median {median:>10.2?}  worst {worst:>10.2?}");
    };
    type Query<'a> = (
        &'a str,
        Box<dyn Fn(&Connection) -> Result<usize, StoreError> + 'a>,
    );
    let queries: Vec<Query> = vec![
        ("accounts", Box::new(|data| Ok(accounts(data)?.len()))),
        ("pots", Box::new(|data| Ok(pots(data)?.len()))),
        (
            "first 100 movements",
            Box::new(|data| Ok(movements(data, &ALWAYS, 0, 100)?.len())),
        ),
        (
            "last 100 movements",
            Box::new(|data| Ok(movements(data, &ALWAYS, 49_900, 100)?.len())),
        ),
        (
            "movements of a month",
            Box::new(|data| Ok(movements(data, &month, 0, u32::MAX)?.len())),
        ),
        (
            "balance of every pot",
            Box::new(|data| Ok(pot_balances(data, TODAY)?.len())),
        ),
        (
            "balance of every account",
            Box::new(|data| Ok(account_balances(data, TODAY)?.len())),
        ),
        (
            "spending of a month",
            Box::new(|data| Ok(usize::from(spending(data, &month)? > Money::default()))),
        ),
        (
            "spending of all time",
            Box::new(|data| Ok(usize::from(spending(data, &ALWAYS)? > Money::default()))),
        ),
        (
            "income of a month",
            Box::new(|data| Ok(usize::from(income(data, &month)? > Money::default()))),
        ),
        (
            "income of all time",
            Box::new(|data| Ok(usize::from(income(data, &ALWAYS)? > Money::default()))),
        ),
        (
            "categories of a month",
            Box::new(|data| Ok(spending_by_category(data, &month)?.len())),
        ),
        (
            "categories of all time",
            Box::new(|data| Ok(spending_by_category(data, &ALWAYS)?.len())),
        ),
    ];
    for (name, query) in &queries {
        let Ok(Opening::Opened(database)) = open(&path, &ledger.keys) else {
            panic!("it should open the database");
        };
        let times = (0..RUNS)
            .map(|_| {
                let start = Instant::now();
                let rows = database.read(|data| query(data)).unwrap();
                let time = start.elapsed();
                assert!(rows > 0, "{name}");
                time
            })
            .collect();
        report(name, times);
    }

    let mut save_and_undo = [Vec::new(), Vec::new()];
    for _ in 0..RUNS {
        let expense = ids.movement(MovementId(Uuid::now_v7()), &draft);
        let start = Instant::now();
        ledger
            .database
            .write(|change| save_movement(change, &expense))
            .unwrap();
        ledger.read(|data| pot_balances(data, TODAY));
        save_and_undo[0].push(start.elapsed());
        let start = Instant::now();
        assert!(ledger.database.undo().unwrap());
        save_and_undo[1].push(start.elapsed());
    }
    let [save, undo] = save_and_undo;
    report("save an expense and read the balances", save);
    report("undo it", undo);
    assert!(slowest < Duration::from_millis(100), "{slowest:?}");
}

#[test]
fn a_backup_restored_in_another_folder_gives_the_same_figures() {
    let mut ledger = Ledger::with_sample(500);
    let december = date(2026, 12, 1)..=date(2026, 12, 31);
    let before = ledger.figures(TODAY, &december);
    let movements = ledger.movements();

    let key = ledger.keys.load().unwrap().unwrap();
    let code = key.recovery_code();
    let backups = Backups::new(&ledger.folder.join("aduo.db"), key, &ledger.folder);
    assert!(backups.back_up_if_due(TODAY.at(9, 0, 0, 0)).unwrap().made);
    let copy = &backups.weekly().unwrap()[0].path;
    ledger.sql("UPDATE pot SET initial_cents = initial_cents + 1");
    assert_ne!(ledger.figures(TODAY, &december), before);

    let elsewhere = ledger.folder.join("elsewhere/aduo.db");
    let key = Key::from_recovery_code(&code).unwrap();
    let restored = Backups::new(&elsewhere, key, &ledger.folder)
        .restore_unopened(copy, TODAY.at(10, 0, 0, 0))
        .unwrap();
    ledger.database = restored;
    assert_eq!(ledger.figures(TODAY, &december), before);
    assert_eq!(ledger.movements(), movements);
}
