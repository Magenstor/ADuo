//! Keeps the expenses in memory, as slowly as a busy database would.

use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    thread,
    time::Duration,
};

use super::model::{Expense, ExpenseError};

pub struct Store {
    expenses: Mutex<Vec<Expense>>,
    delay: Duration,
}

impl Store {
    pub fn new(delay: Duration) -> Self {
        Self {
            expenses: Mutex::default(),
            delay,
        }
    }

    /// Blocks the calling thread for the whole delay.
    pub fn save(&self, concept: &str, cents: i64) -> Result<(), ExpenseError> {
        let expense = Expense::new(concept, cents)?;
        thread::sleep(self.delay);
        // The only write, and the last step: a save cut short leaves nothing behind.
        self.lock().push(expense);
        Ok(())
    }

    pub fn expenses(&self) -> Vec<Expense> {
        self.lock().clone()
    }

    fn lock(&self) -> MutexGuard<'_, Vec<Expense>> {
        // One push is all that happens under the lock, so a panic cannot leave it half done.
        self.expenses.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
