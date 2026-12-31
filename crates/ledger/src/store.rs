//! Queries and writes of accounts, pots and movements. No query lists or adds up deleted rows.
//!
//! The writes take an open [`Change`], so a feature can save several things that are undone
//! together.

use std::ops::RangeInclusive;

use jiff::civil::Date;
use money::{Money, Overflow};
use rusqlite::{Connection, ErrorCode, Row, named_params, params};
use storage::Change;
use thiserror::Error;
use uuid::Uuid;

use crate::{
    Account, AccountId, Adjustment, Amount, CategoryId, Cost, Direction, Expense, Income, Movement,
    MovementId, MovementKind, OwedShare, PersonId, Pot, PotId, Repayment, TagId, Transfer,
};

#[cfg(test)]
mod tests;

/// Its texts go to the log: they never include saved data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum StoreError {
    #[error("the movement does not exist or was deleted")]
    NoMovement,
    #[error("the movement uses something that was deleted")]
    UsesDeleted,
    #[error(transparent)]
    Overflow(#[from] Overflow),
    #[error("a saved row breaks the rules of the ledger")]
    BadRow,
    #[error("database error: {0:?}")]
    Database(ErrorCode),
}

impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        match &error {
            rusqlite::Error::SqliteFailure(_, Some(text)) if text == "integer overflow" => {
                Overflow.into()
            }
            _ => error
                .sqlite_error_code()
                .map_or(Self::BadRow, Self::Database),
        }
    }
}

/// Adds the movement, or replaces the one with the same id.
pub fn save_movement(change: &Change, movement: &Movement) -> Result<(), StoreError> {
    let row = MovementRow::from(&movement.kind);
    refuse_deleted(change, &row)?;
    let id = movement.id.0.to_string();
    let saved = change
        .prepare(
            "INSERT INTO movement (id, kind, date, note, amount_cents, pot_id, to_pot_id, concept,
                category_id, person_id, owed_cents, direction, created_at, updated_at)
            VALUES (:id, :kind, :date, :note, :amount, :pot, :to_pot, :concept,
                :category, :person, :owed, :direction, :now, :now)
            ON CONFLICT (id) DO UPDATE SET kind = excluded.kind, date = excluded.date,
                note = excluded.note, amount_cents = excluded.amount_cents,
                pot_id = excluded.pot_id, to_pot_id = excluded.to_pot_id,
                concept = excluded.concept, category_id = excluded.category_id,
                person_id = excluded.person_id, owed_cents = excluded.owed_cents,
                direction = excluded.direction, updated_at = excluded.updated_at
            WHERE deleted_at IS NULL",
        )?
        .execute(named_params! {
            ":id": id,
            ":kind": row.kind,
            ":date": movement.date.to_string(),
            ":note": movement.note,
            ":amount": row.amount.cents(),
            ":pot": row.pot.0.to_string(),
            ":to_pot": row.to_pot.map(|pot| pot.0.to_string()),
            ":concept": row.concept,
            ":category": row.category.map(|category| category.0.to_string()),
            ":person": row.person.map(|person| person.0.to_string()),
            ":owed": row.owed.map(Money::cents),
            ":direction": row.direction,
            ":now": change.now(),
        })?;
    if saved == 0 {
        return Err(StoreError::NoMovement);
    }
    save_tags(change, &id, row.tags)
}

fn refuse_deleted(change: &Change, row: &MovementRow) -> Result<(), StoreError> {
    let used = [
        ("pot", Some(row.pot.0)),
        ("pot", row.to_pot.map(|pot| pot.0)),
        ("category", row.category.map(|category| category.0)),
        ("person", row.person.map(|person| person.0)),
    ]
    .into_iter()
    .chain(row.tags.iter().map(|tag| ("tag", Some(tag.0))));
    for (table, id) in used {
        let deleted: bool = change.query_row(
            &format!(
                "SELECT EXISTS (SELECT 1 FROM {table} WHERE id = ?1 AND deleted_at IS NOT NULL)"
            ),
            [id.map(|id| id.to_string())],
            |row| row.get(0),
        )?;
        if deleted {
            return Err(StoreError::UsesDeleted);
        }
    }
    Ok(())
}

fn save_tags(change: &Change, movement: &str, tags: &[TagId]) -> Result<(), StoreError> {
    let tags: Vec<String> = tags.iter().map(|tag| tag.0.to_string()).collect();
    let saved: Vec<String> = change
        .prepare("SELECT tag_id FROM movement_tag WHERE movement_id = ?1 AND deleted_at IS NULL")?
        .query_map([movement], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    for tag in saved.iter().filter(|tag| !tags.contains(tag)) {
        change
            .prepare(
                "UPDATE movement_tag SET deleted_at = ?1, updated_at = ?1
                WHERE movement_id = ?2 AND tag_id = ?3 AND deleted_at IS NULL",
            )?
            .execute(params![change.now(), movement, tag])?;
    }
    for tag in &tags {
        change
            .prepare(
                "INSERT INTO movement_tag (id, movement_id, tag_id, created_at, updated_at)
                VALUES (?1, ?2, ?3, ?4, ?4)
                ON CONFLICT (movement_id, tag_id) WHERE deleted_at IS NULL DO NOTHING",
            )?
            .execute(params![
                Uuid::now_v7().to_string(),
                movement,
                tag,
                change.now()
            ])?;
    }
    Ok(())
}

pub fn delete_movement(change: &Change, id: MovementId) -> Result<(), StoreError> {
    let deleted = change.execute(
        "UPDATE movement SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
        params![change.now(), id.0.to_string()],
    )?;
    if deleted == 0 {
        return Err(StoreError::NoMovement);
    }
    Ok(())
}

pub fn accounts(data: &Connection) -> Result<Vec<Account>, StoreError> {
    data.prepare("SELECT id, name FROM account WHERE deleted_at IS NULL ORDER BY position, id")?
        .query_and_then([], |row| {
            Ok(Account {
                id: AccountId(id(row, "id")?),
                name: row.get("name")?,
            })
        })?
        .collect()
}

pub fn pots(data: &Connection) -> Result<Vec<Pot>, StoreError> {
    data.prepare(
        "SELECT id, account_id, name, initial_cents FROM pot
        WHERE deleted_at IS NULL ORDER BY position, id",
    )?
    .query_and_then([], |row| {
        Ok(Pot {
            id: PotId(id(row, "id")?),
            account: AccountId(id(row, "account_id")?),
            name: row.get("name")?,
            initial: money(row, "initial_cents")?,
        })
    })?
    .collect()
}

/// One page of the movements of a period, from the newest day to the oldest.
pub fn movements(
    data: &Connection,
    period: &RangeInclusive<Date>,
    offset: u32,
    limit: u32,
) -> Result<Vec<Movement>, StoreError> {
    data.prepare(
        "SELECT id, kind, date, note, amount_cents, pot_id, to_pot_id, concept,
            (SELECT id FROM category WHERE id = category_id AND deleted_at IS NULL) AS category_id,
            person_id, owed_cents, direction,
            (SELECT group_concat(tag.id ORDER BY movement_tag.id)
                FROM movement_tag JOIN tag ON tag.id = tag_id
                WHERE movement_id = movement.id AND movement_tag.deleted_at IS NULL
                    AND tag.deleted_at IS NULL) AS tag_ids
        FROM movement WHERE deleted_at IS NULL AND date BETWEEN ?1 AND ?2
        ORDER BY date DESC, id DESC LIMIT ?3 OFFSET ?4",
    )?
    .query_and_then(
        params![
            period.start().to_string(),
            period.end().to_string(),
            limit,
            offset
        ],
        read_movement,
    )?
    .collect()
}

const POT_CHANGES: &str = "WITH pot_change (pot_id, cents) AS (
        SELECT id, initial_cents FROM pot
        UNION ALL
        SELECT pot_id, sum(CASE
            WHEN kind IN ('income', 'adjustment') OR direction = 'received' THEN amount_cents
            ELSE -amount_cents END)
        FROM movement WHERE deleted_at IS NULL AND date <= :day GROUP BY pot_id
        UNION ALL
        SELECT to_pot_id, sum(amount_cents)
        FROM movement WHERE to_pot_id IS NOT NULL AND deleted_at IS NULL AND date <= :day
        GROUP BY to_pot_id
    )";

/// The balance of every pot at the end of a day.
pub fn pot_balances(data: &Connection, day: Date) -> Result<Vec<(PotId, Money)>, StoreError> {
    data.prepare(&format!(
        "{POT_CHANGES} SELECT pot.id, sum(cents) AS cents
        FROM pot JOIN pot_change ON pot_id = pot.id
        WHERE deleted_at IS NULL GROUP BY pot.id ORDER BY position, pot.id"
    ))?
    .query_and_then(named_params! { ":day": day.to_string() }, |row| {
        Ok((PotId(id(row, "id")?), money(row, "cents")?))
    })?
    .collect()
}

/// The balance of every account at the end of a day.
pub fn account_balances(
    data: &Connection,
    day: Date,
) -> Result<Vec<(AccountId, Money)>, StoreError> {
    data.prepare(&format!(
        "{POT_CHANGES} SELECT account.id, coalesce(sum(cents), 0) AS cents
        FROM account
        LEFT JOIN pot ON account_id = account.id AND pot.deleted_at IS NULL
        LEFT JOIN pot_change ON pot_id = pot.id
        WHERE account.deleted_at IS NULL
        GROUP BY account.id ORDER BY account.position, account.id"
    ))?
    .query_and_then(named_params! { ":day": day.to_string() }, |row| {
        Ok((AccountId(id(row, "id")?), money(row, "cents")?))
    })?
    .collect()
}

/// Your own part of the expenses of a period.
pub fn spending(data: &Connection, period: &RangeInclusive<Date>) -> Result<Money, StoreError> {
    total(
        data,
        period,
        "SELECT coalesce(sum(amount_cents - coalesce(owed_cents, 0)), 0) FROM movement
        WHERE kind = 'expense' AND deleted_at IS NULL AND date BETWEEN ?1 AND ?2",
    )
}

pub fn income(data: &Connection, period: &RangeInclusive<Date>) -> Result<Money, StoreError> {
    total(
        data,
        period,
        "SELECT coalesce(sum(amount_cents), 0) FROM movement
        WHERE kind = 'income' AND deleted_at IS NULL AND date BETWEEN ?1 AND ?2",
    )
}

fn total(data: &Connection, period: &RangeInclusive<Date>, sql: &str) -> Result<Money, StoreError> {
    let cents = data.prepare(sql)?.query_row(
        [period.start().to_string(), period.end().to_string()],
        |row| row.get(0),
    )?;
    Ok(Money::from_cents(cents))
}

/// Your own part of the expenses of a period, for each category that has any.
pub fn spending_by_category(
    data: &Connection,
    period: &RangeInclusive<Date>,
) -> Result<Vec<(Option<CategoryId>, Money)>, StoreError> {
    data.prepare(
        "WITH spent (category_id, cents) AS (
            SELECT category_id, sum(amount_cents - coalesce(owed_cents, 0)) FROM movement
            WHERE kind = 'expense' AND deleted_at IS NULL AND date BETWEEN ?1 AND ?2
            GROUP BY category_id
        )
        SELECT category.id, sum(spent.cents) AS cents
        FROM spent LEFT JOIN category ON category.id = category_id AND deleted_at IS NULL
        GROUP BY category.id ORDER BY cents DESC, category.id",
    )?
    .query_and_then(
        [period.start().to_string(), period.end().to_string()],
        |row| {
            Ok((
                optional_id(row, "id")?.map(CategoryId),
                money(row, "cents")?,
            ))
        },
    )?
    .collect()
}

struct MovementRow<'a> {
    kind: &'static str,
    amount: Money,
    pot: PotId,
    to_pot: Option<PotId>,
    concept: Option<&'a str>,
    category: Option<CategoryId>,
    person: Option<PersonId>,
    owed: Option<Money>,
    direction: Option<&'static str>,
    tags: &'a [TagId],
}

impl<'a> MovementRow<'a> {
    fn new(kind: &'static str, pot: PotId, amount: Money) -> Self {
        Self {
            kind,
            amount,
            pot,
            to_pot: None,
            concept: None,
            category: None,
            person: None,
            owed: None,
            direction: None,
            tags: &[],
        }
    }
}

impl<'a> From<&'a MovementKind> for MovementRow<'a> {
    fn from(kind: &'a MovementKind) -> Self {
        match kind {
            MovementKind::Expense(expense) => Self {
                concept: Some(&expense.concept),
                category: expense.category,
                person: expense.cost.share().map(|share| share.person),
                owed: expense.cost.share().map(|share| share.amount.money()),
                tags: &expense.tags,
                ..Self::new("expense", expense.pot, expense.cost.amount().money())
            },
            MovementKind::Income(income) => Self {
                concept: Some(&income.concept),
                tags: &income.tags,
                ..Self::new("income", income.pot, income.amount.money())
            },
            MovementKind::Transfer(transfer) => Self {
                to_pot: Some(transfer.to()),
                ..Self::new("transfer", transfer.from(), transfer.amount().money())
            },
            MovementKind::Adjustment(adjustment) => {
                Self::new("adjustment", adjustment.pot(), adjustment.change())
            }
            MovementKind::Repayment(repayment) => Self {
                person: Some(repayment.person),
                direction: Some(match repayment.direction {
                    Direction::Received => "received",
                    Direction::Paid => "paid",
                }),
                ..Self::new("repayment", repayment.pot, repayment.amount.money())
            },
        }
    }
}

fn read_movement(row: &Row) -> Result<Movement, StoreError> {
    let pot = PotId(id(row, "pot_id")?);
    let cents = money(row, "amount_cents")?;
    let amount = || Amount::new(cents).map_err(|_| StoreError::BadRow);
    let person = || optional_id(row, "person_id").map(|id| id.map(PersonId));
    let kind = match text(row, "kind")?.as_str() {
        "expense" => MovementKind::Expense(Expense {
            pot,
            concept: text(row, "concept")?,
            category: optional_id(row, "category_id")?.map(CategoryId),
            tags: tags(row)?,
            cost: match person()? {
                None => Cost::own(amount()?),
                Some(person) => {
                    let owed = Amount::new(money(row, "owed_cents")?);
                    let amount = amount()?;
                    owed.and_then(|owed| {
                        Cost::shared(
                            amount,
                            OwedShare {
                                person,
                                amount: owed,
                            },
                        )
                    })
                    .map_err(|_| StoreError::BadRow)?
                }
            },
        }),
        "income" => MovementKind::Income(Income {
            pot,
            concept: text(row, "concept")?,
            tags: tags(row)?,
            amount: amount()?,
        }),
        "transfer" => MovementKind::Transfer(
            Transfer::new(pot, PotId(id(row, "to_pot_id")?), amount()?)
                .map_err(|_| StoreError::BadRow)?,
        ),
        "adjustment" => {
            MovementKind::Adjustment(Adjustment::new(pot, cents).map_err(|_| StoreError::BadRow)?)
        }
        "repayment" => MovementKind::Repayment(Repayment {
            pot,
            person: person()?.ok_or(StoreError::BadRow)?,
            amount: amount()?,
            direction: match text(row, "direction")?.as_str() {
                "received" => Direction::Received,
                "paid" => Direction::Paid,
                _ => return Err(StoreError::BadRow),
            },
        }),
        _ => return Err(StoreError::BadRow),
    };
    Ok(Movement {
        id: MovementId(id(row, "id")?),
        date: text(row, "date")?.parse().map_err(|_| StoreError::BadRow)?,
        note: text(row, "note")?,
        kind,
    })
}

fn tags(row: &Row) -> Result<Vec<TagId>, StoreError> {
    let ids: Option<String> = row.get("tag_ids")?;
    ids.iter()
        .flat_map(|ids| ids.split(','))
        .map(|id| parse_id(id).map(TagId))
        .collect()
}

fn money(row: &Row, column: &str) -> Result<Money, StoreError> {
    Ok(Money::from_cents(row.get(column)?))
}

fn text(row: &Row, column: &str) -> Result<String, StoreError> {
    Ok(row.get(column)?)
}

fn id(row: &Row, column: &str) -> Result<Uuid, StoreError> {
    parse_id(&text(row, column)?)
}

fn optional_id(row: &Row, column: &str) -> Result<Option<Uuid>, StoreError> {
    let id: Option<String> = row.get(column)?;
    id.as_deref().map(parse_id).transpose()
}

fn parse_id(id: &str) -> Result<Uuid, StoreError> {
    Uuid::parse_str(id).map_err(|_| StoreError::BadRow)
}
