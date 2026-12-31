//! Invented data for development and tests. It is the same on every run, except for the ids.

use jiff::{ToSpan, civil::Date};
use money::Money;
use rusqlite::params;
use storage::Change;
use uuid::Uuid;

use crate::{
    Adjustment, Amount, CategoryId, Cost, Direction, Expense, Income, Movement, MovementError,
    MovementId, MovementKind, OwedShare, PersonId, PotId, Repayment, TagId, Transfer,
    store::{StoreError, save_movement},
};

const ACCOUNTS: [&str; 3] = ["Cuenta nómina", "Cuenta ahorro", "Fondo"];

struct SamplePot {
    name: &'static str,
    account: usize,
    initial_cents: i64,
    is_available: bool,
}

const POTS: [SamplePot; 5] = [
    SamplePot {
        name: "Diario",
        account: 0,
        initial_cents: 124_000,
        is_available: true,
    },
    SamplePot {
        name: "Casa",
        account: 0,
        initial_cents: 60_000,
        is_available: true,
    },
    SamplePot {
        name: "Colchón",
        account: 1,
        initial_cents: 450_000,
        is_available: false,
    },
    SamplePot {
        name: "Vacaciones",
        account: 1,
        initial_cents: 85_000,
        is_available: false,
    },
    SamplePot {
        name: "Inversión",
        account: 2,
        initial_cents: 350_000,
        is_available: false,
    },
];

const PEOPLE: [&str; 3] = ["Ana", "Luis", "Marta"];

const TAGS: [&str; 4] = ["viaje", "regalo", "trabajo", "capricho"];

const CATEGORIES: [&str; 12] = [
    "Comida",
    "Bares",
    "Transporte",
    "Casa",
    "Luz y agua",
    "Ocio",
    "Ropa",
    "Salud",
    "Regalos",
    "Libros",
    "Deporte",
    "Otros",
];

const CONCEPTS: [&str; 8] = [
    "Mercado",
    "Cena en el puerto",
    "Billete de tren",
    "Farmacia",
    "Cine",
    "Ferretería",
    "Panadería",
    "Librería",
];

/// Adds accounts, pots, categories, tags, people and `count` movements, 14 a day up to `today`.
/// The database has to be empty.
pub fn fill(change: &Change, today: Date, count: u32) -> Result<(), StoreError> {
    let accounts = insert(change, "account", &ACCOUNTS)?;
    let mut pots = Vec::new();
    for (position, pot) in (1_i64..).zip(POTS) {
        let id = Uuid::now_v7();
        change.execute(
            "INSERT INTO pot (id, account_id, name, initial_cents, is_available, color, position,
                created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6, ?7, ?7)",
            params![
                id.to_string(),
                accounts[pot.account].to_string(),
                pot.name,
                pot.initial_cents,
                pot.is_available,
                position,
                change.now()
            ],
        )?;
        pots.push(PotId(id));
    }
    let categories = insert(change, "category", &CATEGORIES)?;
    let tags = insert(change, "tag", &TAGS)?;
    let people = insert(change, "person", &PEOPLE)?;

    let mut dice = Dice(1);
    for index in 0..count {
        let date = today
            .checked_sub(i64::from(index / 14).days())
            .map_err(|_| StoreError::BadRow)?;
        let kind =
            kind(&mut dice, &pots, &categories, &tags, &people).map_err(|_| StoreError::BadRow)?;
        let note = if dice.one_in(10) {
            "Dato inventado"
        } else {
            ""
        };
        save_movement(
            change,
            &Movement {
                id: MovementId(Uuid::now_v7()),
                date,
                note: note.into(),
                kind,
            },
        )?;
    }
    Ok(())
}

fn insert(change: &Change, table: &str, names: &[&str]) -> Result<Vec<Uuid>, StoreError> {
    let own_column = match table {
        "account" => ", position",
        "person" => ", initial_debt_cents",
        _ => "",
    };
    let own_value = if own_column.is_empty() { "" } else { ", 0" };
    let mut ids = Vec::new();
    for name in names {
        let id = Uuid::now_v7();
        change.execute(
            &format!(
                "INSERT INTO {table} (id, name, created_at, updated_at{own_column})
                VALUES (?1, ?2, ?3, ?3{own_value})"
            ),
            params![id.to_string(), name, change.now()],
        )?;
        ids.push(id);
    }
    Ok(ids)
}

fn kind(
    dice: &mut Dice,
    pots: &[PotId],
    categories: &[Uuid],
    tags: &[Uuid],
    people: &[Uuid],
) -> Result<MovementKind, MovementError> {
    let pot = dice.pick(pots);
    let person = PersonId(dice.pick(people));
    let cents = i64::from(dice.roll(9_000)) + 100;
    let amount = Amount::new(Money::from_cents(cents))?;
    let tags = if dice.one_in(5) {
        vec![TagId(dice.pick(tags))]
    } else {
        Vec::new()
    };
    Ok(match dice.roll(100) {
        0..85 => MovementKind::Expense(Expense {
            pot,
            concept: dice.pick(&CONCEPTS).into(),
            category: (!dice.one_in(20)).then(|| CategoryId(dice.pick(categories))),
            tags,
            cost: if dice.one_in(12) {
                let half = Amount::new(Money::from_cents(cents / 2))?;
                Cost::shared(
                    amount,
                    OwedShare {
                        person,
                        amount: half,
                    },
                )?
            } else {
                Cost::own(amount)
            },
        }),
        85..90 => MovementKind::Income(Income {
            pot,
            concept: "Nómina".into(),
            tags,
            amount: Amount::new(Money::from_cents(cents * 20))?,
        }),
        90..95 => {
            let (from, to) = if pot == pots[0] {
                (pot, pots[1])
            } else {
                (pots[0], pot)
            };
            MovementKind::Transfer(Transfer::new(from, to, amount)?)
        }
        95..97 => MovementKind::Adjustment(Adjustment::new(pot, Money::from_cents(-cents))?),
        roll => MovementKind::Repayment(Repayment {
            pot,
            person,
            amount,
            direction: if roll == 97 {
                Direction::Paid
            } else {
                Direction::Received
            },
        }),
    })
}

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u32) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let high = u32::try_from(self.0 >> 32).unwrap_or_default();
        high % sides
    }

    fn one_in(&mut self, sides: u32) -> bool {
        self.roll(sides) == 0
    }

    fn pick<T: Copy>(&mut self, options: &[T]) -> T {
        let sides = u32::try_from(options.len()).unwrap_or(1);
        options[self.roll(sides) as usize]
    }
}
