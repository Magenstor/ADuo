use gpui_kit::{App, Global, Rgba, base::apply_system_reduce_motion};
use objc2_app_kit::NSWorkspace;

use crate::tokens::color;

struct ReduceTransparency(bool);

impl Global for ReduceTransparency {}

/// gpui-kit does not watch these settings on macOS. Call it when a window becomes active.
pub fn follow_system(cx: &mut App) {
    apply_system_reduce_motion(cx);
    let workspace = NSWorkspace::sharedWorkspace();
    reduce_transparency(workspace.accessibilityDisplayShouldReduceTransparency(), cx);
}

pub fn reduce_transparency(reduce: bool, cx: &mut App) {
    cx.set_global(ReduceTransparency(reduce));
    cx.refresh_windows();
}

pub fn glass(cx: &App) -> Rgba {
    match cx.try_global() {
        Some(ReduceTransparency(true)) => color::MENU,
        _ => color::GLASS,
    }
}
