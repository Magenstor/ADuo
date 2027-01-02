//! Drives the real screen in a headless window, with a store that answers at once.

use std::{
    cell::Cell,
    io::{self, Read as _},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, ElementId, TestAppContext, WeakEntity, Window,
    test::TestWindowExt,
};

use super::{model::Expense, store::Store, view::ExampleView};
use crate::{log::Log, state::AppState};

fn error_id() -> ElementId {
    (ElementId::from("concept"), "error").into()
}

struct Screen {
    window: AnyWindowHandle,
    store: Arc<Store>,
    /// Weak, so the tests see whether the app itself keeps the state alive.
    state: WeakEntity<AppState>,
    /// Stands in for `App::quit`, which does nothing on the test platform.
    has_quit: Rc<Cell<bool>>,
}

impl Screen {
    async fn open(cx: &mut TestAppContext) -> Self {
        let store = Arc::new(Store::new(Duration::ZERO));
        let has_quit = Rc::new(Cell::new(false));
        let quit = has_quit.clone();
        let (opening, state) = cx.update(|cx| {
            gpui_kit::init(cx);
            let state = cx.new(|_| AppState::new(store.clone()));
            crate::quit_after_last_window(&state, move |_| quit.set(true), cx);
            let weak = state.downgrade();
            let options = crate::window_options(cx);
            let opening = gpui_kit::open_window(options, cx, move |window, cx| {
                cx.new(|cx| ExampleView::new(state, window, cx))
            });
            (opening, weak)
        });
        let (window, _) = opening.await.unwrap();
        cx.run_until_parked();
        Self {
            window,
            store,
            state,
            has_quit,
        }
    }

    /// Uses the window without letting any background work run.
    fn update(&self, cx: &mut TestAppContext, act: impl FnOnce(&mut Window, &mut App)) {
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            act(window, cx);
        })
        .unwrap();
    }
}

#[gpui_kit::test]
async fn the_window_answers_while_an_expense_is_being_saved(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.update(cx, |window, cx| {
        assert_eq!(window.find("save-status").label(), Some("Listo"));
        assert!(window.find("expenses-empty").visible());
        window.click("concept", cx);
        window.input("Cena", cx);
        window.click("save", cx);

        assert_eq!(
            window.find("save-status").label(),
            Some("Guardando el gasto…")
        );
        window.click("concept", cx);
        window.input(" fuera", cx);
        assert_eq!(window.find("concept").value(), Some("Cena fuera"));
        assert!(window.try_find(("expense", 0_usize)).is_none());
        // A second save while the first one runs is ignored.
        window.press("enter", cx);
    });

    // Runs only background tasks, so the save cannot be work of the window's thread.
    assert!(screen.store.expenses().is_empty());
    while cx.dispatcher.tick(true) {}
    assert_eq!(screen.store.expenses().len(), 1);

    cx.run_until_parked();
    screen.update(cx, |window, _| {
        assert_eq!(window.find("save-status").label(), Some("Listo"));
        assert_eq!(window.find(("expense", 0_usize)).value(), Some("Cena"));
        assert_eq!(window.find("concept").value(), Some("Cena fuera"));
    });
}

#[gpui_kit::test]
async fn an_error_says_what_to_do_and_trying_again_clears_it(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.update(cx, |window, cx| {
        window.click("concept", cx);
        window.input("  ", cx);
        window.click("save", cx);
    });

    cx.run_until_parked();
    screen.update(cx, |window, cx| {
        assert_eq!(
            window.find(error_id()).label(),
            Some("Escribe un concepto, por ejemplo «Cena».")
        );
        assert_eq!(window.find("concept").value(), Some("  "));
        window.click("concept", cx);
        window.input("Cena", cx);
        window.press("enter", cx);
    });
    screen.update(cx, |window, _| {
        assert_eq!(
            window.find("save-status").label(),
            Some("Guardando el gasto…")
        );
        assert!(window.try_find(error_id()).is_none());
    });

    cx.run_until_parked();
    screen.update(cx, |window, _| {
        assert!(window.try_find(error_id()).is_none());
        assert_eq!(window.find(("expense", 0_usize)).value(), Some("Cena"));
    });
}

#[gpui_kit::test]
async fn closing_the_window_does_not_cut_a_save_short(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.update(cx, |window, cx| {
        window.click("concept", cx);
        window.input("Cena", cx);
        window.click("save", cx);
        window.remove_window();
    });
    assert!(cx.windows().is_empty());
    assert!(screen.store.expenses().is_empty());
    let state = screen.state.upgrade().expect("the app keeps the state");
    assert!(state.read_with(cx, |state, _| state.is_saving()));
    assert!(!screen.has_quit.get());

    cx.run_until_parked();
    assert!(screen.has_quit.get());
    let whole = Expense::new("Cena", 1250).unwrap();
    assert!(screen.store.expenses() == [whole]);
}

#[gpui_kit::test]
async fn closing_the_window_at_rest_quits(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    assert!(!screen.has_quit.get());
    screen.update(cx, |window, _| window.remove_window());
    assert!(screen.has_quit.get());
}

#[gpui_kit::test]
async fn the_log_tells_what_happened_but_not_what_was_typed(cx: &mut TestAppContext) {
    let (mut output, writer) = io::pipe().unwrap();
    // With a single subscriber, `tracing` lets a parallel test's thread switch our events off.
    let _second = tracing::Dispatch::new(Log::new(io::sink()));
    let logging = tracing::subscriber::set_default(Log::new(writer));
    let screen = Screen::open(cx).await;

    screen.update(cx, |window, cx| {
        window.click("concept", cx);
        window.input("Cena", cx);
        window.press("enter", cx);
    });
    cx.run_until_parked();
    screen.update(cx, |window, cx| {
        window.press("secondary-a", cx);
        window.press("backspace", cx);
        window.press("enter", cx);
    });
    cx.run_until_parked();
    tracing::error!(target: "appkit::window", "a library wrote Cena");

    drop(logging);
    let mut log = String::new();
    output.read_to_string(&mut log).unwrap();
    // The whole line, except the digits of the duration: nothing else may slip in.
    let lines: Vec<_> = log
        .lines()
        .map(|line| line.replace(|c: char| c.is_ascii_digit(), ""))
        .collect();
    assert_eq!(
        lines,
        [
            "INFO app::state expense saved elapsed_ms=",
            "WARN app::state expense not saved elapsed_ms= error=empty concept",
        ]
    );
    for secret in ["Cena", "1250", "12,50"] {
        assert!(!log.contains(secret), "{log}");
    }
}
