//! What the whole app shares. It has a single owner, which tells the screens when it changes.

use std::{sync::Arc, time::Instant};

use gpui_kit::{App, AppContext as _, Context, EventEmitter, SharedString, Task};
use tracing::{info, warn};

use crate::example::{
    model::{Expense, ExpenseError},
    store::Store,
};

/// Invented. The example does not ask for an amount: the Money type arrives with issue #34.
const EXAMPLE_CENTS: i64 = 1250;

pub enum SaveEvent {
    Saved,
    Failed(ExpenseError),
}

pub struct AppState {
    store: Arc<Store>,
    saving: bool,
}

impl EventEmitter<SaveEvent> for AppState {}

impl AppState {
    pub fn new(store: Arc<Store>) -> Self {
        Self {
            store,
            saving: false,
        }
    }

    pub fn is_saving(&self) -> bool {
        self.saving
    }

    /// The caller owns the task: dropping it discards the answer.
    pub fn expenses(&self, cx: &App) -> Task<Vec<Expense>> {
        let store = self.store.clone();
        cx.background_spawn(async move { store.expenses() })
    }

    /// Saves in the background and emits a [`SaveEvent`]. Ignored while another save runs.
    pub fn save(&mut self, concept: SharedString, cx: &mut Context<Self>) {
        if self.saving {
            return;
        }
        self.saving = true;
        cx.notify();

        let store = self.store.clone();
        let started = Instant::now();
        let work = cx.background_spawn(async move { store.save(&concept, EXAMPLE_CENTS) });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                this.saving = false;
                let elapsed_ms = started.elapsed().as_millis();
                cx.emit(match result {
                    Ok(()) => {
                        info!(elapsed_ms, "expense saved");
                        SaveEvent::Saved
                    }
                    Err(error) => {
                        warn!(elapsed_ms, %error, "expense not saved");
                        SaveEvent::Failed(error)
                    }
                });
                cx.notify();
            })
        })
        // Detached: closing the window that asked must not cancel a save.
        .detach();
    }
}
