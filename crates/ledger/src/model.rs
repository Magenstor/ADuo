//! What a movement can be, and what it does to the money.
#![deny(
    clippy::arithmetic_side_effects,
    clippy::disallowed_types,
    clippy::float_arithmetic,
    clippy::indexing_slicing,
    clippy::integer_division_remainder_used
)]

use std::ops::RangeInclusive;

use jiff::civil::Date;
use money::{Money, Overflow};
use thiserror::Error;
use uuid::Uuid;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AccountId(pub Uuid);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PotId(pub Uuid);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MovementId(pub Uuid);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PersonId(pub Uuid);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CategoryId(pub Uuid);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TagId(pub Uuid);

/// Why the data of a movement was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum MovementError {
    #[error("the amount is not above zero")]
    AmountNotAboveZero,
    #[error("the part of the other person is above the amount")]
    ShareAboveAmount,
    #[error("a transfer needs two different pots")]
    SamePot,
    #[error("an adjustment has to change the balance")]
    ZeroAdjustment,
}

/// Money above zero. The kind of movement says whether it enters or leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Amount(Money);

impl Amount {
    pub fn new(money: Money) -> Result<Self, MovementError> {
        if money > Money::default() {
            Ok(Self(money))
        } else {
            Err(MovementError::AmountNotAboveZero)
        }
    }

    pub const fn money(self) -> Money {
        self.0
    }
}

/// A real bank account. Its money is the money of its pots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub id: AccountId,
    pub name: String,
}

/// A part of the money of one account, with a purpose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pot {
    pub id: PotId,
    pub account: AccountId,
    pub name: String,
    /// Counts on every date, also before the pot was created.
    pub initial: Money,
}

/// A name to note debts under. Not a user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: PersonId,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Category {
    pub id: CategoryId,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    pub id: TagId,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Movement {
    pub id: MovementId,
    pub date: Date,
    pub note: String,
    pub kind: MovementKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MovementKind {
    Expense(Expense),
    Income(Income),
    Transfer(Transfer),
    Adjustment(Adjustment),
    Repayment(Repayment),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expense {
    pub pot: PotId,
    pub concept: String,
    pub category: Option<CategoryId>,
    pub tags: Vec<TagId>,
    pub cost: Cost,
}

/// What an expense takes out of its pot, and the part of it that is not yours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cost {
    amount: Amount,
    share: Option<Share>,
}

/// The part of an expense that another person owes you.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Share {
    pub person: PersonId,
    pub amount: Amount,
}

impl Cost {
    pub const fn own(amount: Amount) -> Self {
        Self {
            amount,
            share: None,
        }
    }

    /// The share can be the whole amount: then you only lent it.
    pub fn shared(amount: Amount, share: Share) -> Result<Self, MovementError> {
        if share.amount > amount {
            return Err(MovementError::ShareAboveAmount);
        }
        Ok(Self {
            amount,
            share: Some(share),
        })
    }

    pub const fn amount(self) -> Amount {
        self.amount
    }

    pub const fn share(self) -> Option<Share> {
        self.share
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Income {
    pub pot: PotId,
    pub concept: String,
    pub tags: Vec<TagId>,
    pub amount: Amount,
}

/// Money that goes from one pot to a different one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Transfer {
    from: PotId,
    to: PotId,
    amount: Amount,
}

impl Transfer {
    pub fn new(from: PotId, to: PotId, amount: Amount) -> Result<Self, MovementError> {
        if from == to {
            return Err(MovementError::SamePot);
        }
        Ok(Self { from, to, amount })
    }

    pub const fn from(self) -> PotId {
        self.from
    }

    pub const fn to(self) -> PotId {
        self.to
    }

    pub const fn amount(self) -> Amount {
        self.amount
    }
}

/// A correction so that an account matches the bank, or the new value of an investment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Adjustment {
    pot: PotId,
    change: Money,
}

impl Adjustment {
    pub fn new(pot: PotId, change: Money) -> Result<Self, MovementError> {
        if change == Money::default() {
            return Err(MovementError::ZeroAdjustment);
        }
        Ok(Self { pot, change })
    }

    pub const fn pot(self) -> PotId {
        self.pot
    }

    pub const fn change(self) -> Money {
        self.change
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Repayment {
    pub pot: PotId,
    pub person: PersonId,
    pub amount: Amount,
    pub direction: Direction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// They pay you back: it enters the pot.
    Received,
    /// You pay them back: it leaves the pot.
    Paid,
}

impl Movement {
    /// What this movement adds to the balance of one pot, or takes from it.
    pub fn change_to(&self, pot: PotId) -> Result<Money, Overflow> {
        let (changed, change) = match &self.kind {
            MovementKind::Expense(expense) => {
                (expense.pot, expense.cost.amount.money().checked_neg()?)
            }
            MovementKind::Income(income) => (income.pot, income.amount.money()),
            MovementKind::Transfer(transfer) if transfer.from == pot => {
                (pot, transfer.amount.money().checked_neg()?)
            }
            MovementKind::Transfer(transfer) => (transfer.to, transfer.amount.money()),
            MovementKind::Adjustment(adjustment) => (adjustment.pot, adjustment.change),
            MovementKind::Repayment(repayment) => {
                let amount = repayment.amount.money();
                let change = match repayment.direction {
                    Direction::Received => amount,
                    Direction::Paid => amount.checked_neg()?,
                };
                (repayment.pot, change)
            }
        };
        Ok(if changed == pot {
            change
        } else {
            Money::default()
        })
    }

    /// Your own part of an expense. Every other kind of movement is zero.
    pub fn spending(&self) -> Result<Money, Overflow> {
        match &self.kind {
            MovementKind::Expense(Expense { cost, .. }) => match cost.share {
                Some(share) => cost.amount.money().checked_sub(share.amount.money()),
                None => Ok(cost.amount.money()),
            },
            MovementKind::Income(_)
            | MovementKind::Transfer(_)
            | MovementKind::Adjustment(_)
            | MovementKind::Repayment(_) => Ok(Money::default()),
        }
    }

    /// The amount of an income. Every other kind of movement is zero.
    pub fn income(&self) -> Money {
        match &self.kind {
            MovementKind::Income(income) => income.amount.money(),
            MovementKind::Expense(_)
            | MovementKind::Transfer(_)
            | MovementKind::Adjustment(_)
            | MovementKind::Repayment(_) => Money::default(),
        }
    }
}

impl Pot {
    /// The balance at the end of a day.
    pub fn balance_on(&self, date: Date, movements: &[Movement]) -> Result<Money, Overflow> {
        movements
            .iter()
            .filter(|movement| movement.date <= date)
            .try_fold(self.initial, |balance, movement| {
                balance.checked_add(movement.change_to(self.id)?)
            })
    }
}

impl Account {
    /// The balance at the end of a day: the sum of the pots of this account.
    pub fn balance_on(
        &self,
        date: Date,
        pots: &[Pot],
        movements: &[Movement],
    ) -> Result<Money, Overflow> {
        pots.iter()
            .filter(|pot| pot.account == self.id)
            .try_fold(Money::default(), |balance, pot| {
                balance.checked_add(pot.balance_on(date, movements)?)
            })
    }
}

/// What you spent in a period, both ends included.
pub fn spending<'a>(
    period: &RangeInclusive<Date>,
    movements: impl IntoIterator<Item = &'a Movement>,
) -> Result<Money, Overflow> {
    movements
        .into_iter()
        .filter(|movement| period.contains(&movement.date))
        .try_fold(Money::default(), |total, movement| {
            total.checked_add(movement.spending()?)
        })
}

/// What came in during a period, both ends included.
pub fn income<'a>(
    period: &RangeInclusive<Date>,
    movements: impl IntoIterator<Item = &'a Movement>,
) -> Result<Money, Overflow> {
    movements
        .into_iter()
        .filter(|movement| period.contains(&movement.date))
        .try_fold(Money::default(), |total, movement| {
            total.checked_add(movement.income())
        })
}
