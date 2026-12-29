//! What a valid expense is.
#![deny(
    clippy::arithmetic_side_effects,
    clippy::disallowed_types,
    clippy::float_arithmetic,
    clippy::indexing_slicing,
    clippy::integer_division_remainder_used
)]

/// No `Debug`, so an expense cannot end up in the log or in a panic message.
#[derive(Clone, PartialEq)]
pub struct Expense {
    concept: String,
    cents: i64,
}

/// These texts go to the log: they never include what the user typed.
#[derive(Debug, thiserror::Error)]
pub enum ExpenseError {
    #[error("empty concept")]
    EmptyConcept,
}

impl Expense {
    pub fn new(concept: &str, cents: i64) -> Result<Self, ExpenseError> {
        let concept = concept.trim();
        if concept.is_empty() {
            return Err(ExpenseError::EmptyConcept);
        }
        Ok(Self {
            concept: concept.to_owned(),
            cents,
        })
    }

    pub fn concept(&self) -> &str {
        &self.concept
    }
}
