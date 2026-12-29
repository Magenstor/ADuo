//! Opens the window and joins the features.

mod example;
#[cfg(debug_assertions)]
mod gallery;
mod log;
mod state;

use std::{sync::Arc, time::Duration};

use gpui_kit::{
    App, AppContext as _, Entity, TitlebarOptions, WindowBounds, WindowOptions,
    component::TitleBar, px, size,
};

use crate::{
    example::{store::Store, view::ExampleView},
    state::AppState,
};

/// How long the example save takes, to prove that the window does not freeze.
const EXAMPLE_DELAY: Duration = Duration::from_secs(2);

fn main() {
    log::install();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            ui::theme::apply(cx);
            #[cfg(debug_assertions)]
            gallery::init(cx);
            let state = cx.new(|_| AppState::new(Arc::new(Store::new(EXAMPLE_DELAY))));
            quit_after_last_window(&state, App::quit, cx);

            let opening = gpui_kit::open_window(window_options(cx), cx, move |window, cx| {
                cx.new(|cx| ExampleView::new(state, window, cx))
            });
            cx.spawn(async move |cx| {
                let opened = opening.await.is_ok();
                cx.update(|cx| {
                    if opened {
                        cx.activate(true);
                    } else {
                        tracing::error!("the window did not open");
                        cx.quit();
                    }
                });
            })
            .detach();
        });
}

fn window_options(cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, size(px(1120.), px(740.)), cx)),
        window_min_size: Some(size(px(1000.), px(600.))),
        titlebar: Some(TitlebarOptions {
            title: Some("ADuo".into()),
            ..TitleBar::title_bar_options()
        }),
        ..TitleBar::window_options()
    }
}

/// Quits when no window is left, but never in the middle of a save.
fn quit_after_last_window(
    state: &Entity<AppState>,
    quit: impl Fn(&App) + Clone + 'static,
    cx: &mut App,
) {
    let quit_if_done = move |state: &Entity<AppState>, cx: &App| {
        if cx.windows().is_empty() && !state.read(cx).is_saving() {
            quit(cx);
        }
    };
    cx.observe(state, {
        let quit_if_done = quit_if_done.clone();
        move |state, cx| quit_if_done(&state, cx)
    })
    .detach();
    // This closure owns the state, so a save outlives the window that asked for it.
    let state = state.clone();
    cx.on_window_closed(move |cx, _| quit_if_done(&state, cx))
        .detach();
}
