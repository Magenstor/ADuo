//! Opens the window and joins the features.

mod example;
#[cfg(feature = "driver")]
mod frames;
#[cfg(debug_assertions)]
mod gallery;
mod icons;
mod log;
mod placement;
mod shell;
mod state;

use std::{sync::Arc, time::Duration};

use gpui_kit::{
    App, AppContext as _, Context, Entity, TitlebarOptions, Window, WindowBounds, WindowOptions,
    component::TitleBar, point, px, size,
};

use crate::{example::store::Store, icons::Icons, shell::Shell, state::AppState};

/// How long the example save takes, to prove that the window does not freeze.
const EXAMPLE_DELAY: Duration = Duration::from_secs(2);

fn main() {
    log::install();
    gpui_kit::application().with_assets(Icons).run(|cx| {
        gpui_kit::init(cx);
        ui::theme::apply(cx);
        shell::init(cx);
        #[cfg(debug_assertions)]
        gallery::init(cx);
        #[cfg(feature = "driver")]
        frames::init(cx);
        let state = cx.new(|_| AppState::new(Arc::new(Store::new(EXAMPLE_DELAY))));
        quit_after_last_window(&state, App::quit, cx);

        ui::accessibility::follow_system(cx);
        cx.spawn(async move |cx| {
            let file = placement::file();
            let to_read = file.clone();
            let saved = cx.background_spawn(async move { placement::read(&to_read?) });
            let saved = saved.await;
            let opening = cx.update(|cx| {
                let options = match saved {
                    Some(saved) => saved.restore(window_options(cx), cx),
                    None => window_options(cx),
                };
                #[cfg(feature = "driver")]
                let options = frames::at_full_speed(options);
                gpui_kit::open_window(options, cx, |window, cx| {
                    cx.new(|cx| {
                        if let Some(file) = file {
                            placement::remember(file, window, cx);
                        }
                        follow_accessibility_settings(window, cx);
                        Shell::new(state, window, cx)
                    })
                })
            });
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

fn follow_accessibility_settings(window: &mut Window, cx: &mut Context<Shell>) {
    cx.observe_window_activation(window, |_, window, cx| {
        if window.is_window_active() {
            ui::accessibility::follow_system(cx);
        }
    })
    .detach();
}

fn window_options(cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, size(px(1120.), px(740.)), cx)),
        window_min_size: Some(size(px(1000.), px(600.))),
        titlebar: Some(TitlebarOptions {
            title: Some("ADuo".into()),
            traffic_light_position: Some(point(px(28.), px(35.))),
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
