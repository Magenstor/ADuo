//! Money as integer cents, and how to split it without losing one.
#![deny(
    clippy::arithmetic_side_effects,
    clippy::disallowed_types,
    clippy::float_arithmetic,
    clippy::indexing_slicing,
    clippy::integer_division_remainder_used
)]

use std::{
    fmt::{self, Write},
    num::NonZeroU32,
    str::FromStr,
};

use thiserror::Error;

#[cfg(kani)]
mod proofs;
#[cfg(test)]
mod tests;

/// The minus sign of the approved design, U+2212.
const MINUS: char = '−';

/// An exact amount of euros, held as integer cents.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money(i64);

/// The result does not fit in a [`Money`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("the amount is too large")]
pub struct Overflow;

/// Why a text was refused as an amount.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum ParseMoneyError {
    #[error("the amount is empty")]
    Empty,
    #[error("the text is not an amount")]
    NotAnAmount,
    #[error("an amount has at most two decimals")]
    TooManyDecimals,
    #[error(transparent)]
    Overflow(#[from] Overflow),
}

impl Money {
    pub const fn from_cents(cents: i64) -> Self {
        Self(cents)
    }

    pub const fn cents(self) -> i64 {
        self.0
    }

    pub fn checked_add(self, other: Self) -> Result<Self, Overflow> {
        self.0.checked_add(other.0).map(Self).ok_or(Overflow)
    }

    pub fn checked_sub(self, other: Self) -> Result<Self, Overflow> {
        self.0.checked_sub(other.0).map(Self).ok_or(Overflow)
    }

    pub fn checked_neg(self) -> Result<Self, Overflow> {
        self.0.checked_neg().map(Self).ok_or(Overflow)
    }

    /// Splits the amount into parts that add up to exactly the same amount.
    ///
    /// The cents left over go one by one to the first parts: 10,00 in 3 is 3,34, 3,33 and 3,33.
    #[expect(
        clippy::arithmetic_side_effects,
        clippy::integer_division_remainder_used,
        reason = "the leftover is handed out, and it only exists with two parts or more, \
                  where the base is at most half of an i64 and has room for one more cent"
    )]
    pub fn split(self, parts: NonZeroU32) -> impl ExactSizeIterator<Item = Self> {
        let count = i64::from(parts.get());
        let base = self.0 / count;
        let leftover = self.0 % count;
        (0..parts.get()).map(move |index| {
            if u64::from(index) < leftover.unsigned_abs() {
                Self(base + leftover.signum())
            } else {
                Self(base)
            }
        })
    }
}

/// Reads an amount typed by hand, such as `1.200,50`, `12.5`, `45 €` or `8+4,50`.
///
/// A comma starts the decimals. A single dot starts them too, unless exactly three digits
/// follow it: then it groups thousands, as several dots always do. Nothing is rounded: a third
/// decimal is an error.
impl FromStr for Money {
    type Err = ParseMoneyError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.trim();
        if text.is_empty() {
            return Err(ParseMoneyError::Empty);
        }
        text.strip_prefix('+')
            .unwrap_or(text)
            .split('+')
            .try_fold(Self::default(), |total, term| {
                Ok(total.checked_add(parse_term(term)?)?)
            })
    }
}

fn parse_term(term: &str) -> Result<Money, ParseMoneyError> {
    let term = term.trim();
    let (sign, number) = match term.strip_prefix(['-', MINUS]) {
        Some(number) => ("-", number),
        None => ("", term),
    };
    let number = number.strip_suffix('€').unwrap_or(number).trim();
    let (whole, decimals) = split_decimals(number);

    if !is_whole_number(whole) || !decimals.is_none_or(is_digits) {
        return Err(ParseMoneyError::NotAnAmount);
    }
    let decimals = decimals.unwrap_or_default();
    if decimals.len() > 2 {
        return Err(ParseMoneyError::TooManyDecimals);
    }
    // Only digits are left, and the sign is already in place so that i64::MIN can be read.
    // The one way this can fail is an amount that does not fit.
    format!("{sign}{}{decimals:0<2}", whole.replace('.', ""))
        .parse()
        .map(Money)
        .map_err(|_| Overflow.into())
}

fn split_decimals(number: &str) -> (&str, Option<&str>) {
    if let Some((whole, decimals)) = number.split_once(',') {
        return (whole, Some(decimals));
    }
    match number.split_once('.') {
        Some((whole, rest)) if rest.len() != 3 && !rest.contains('.') => (whole, Some(rest)),
        _ => (number, None),
    }
}

fn is_whole_number(whole: &str) -> bool {
    let Some((first, rest)) = whole.split_once('.') else {
        return is_digits(whole);
    };
    is_digits(first)
        && first.len() <= 3
        && !first.starts_with('0')
        && rest
            .split('.')
            .all(|group| is_digits(group) && group.len() == 3)
}

fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Writes `1.234,50 €`. `{:+}` also marks amounts above zero. Width and precision do nothing.
impl fmt::Display for Money {
    #[expect(
        clippy::integer_division_remainder_used,
        reason = "the euros and the cents left over are both written"
    )]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let cents = self.0.unsigned_abs();
        let euros = (cents / 100).to_string();

        if self.0 < 0 {
            f.write_char(MINUS)?;
        } else if self.0 > 0 && f.sign_plus() {
            f.write_char('+')?;
        }
        for (digits_after, digit) in (0..euros.len()).rev().zip(euros.chars()) {
            f.write_char(digit)?;
            if digits_after > 0 && digits_after.is_multiple_of(3) {
                f.write_char('.')?;
            }
        }
        write!(f, ",{:02} €", cents % 100)
    }
}
