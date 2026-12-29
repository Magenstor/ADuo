//! The colors of `DESIGN.md`. No other file writes a raw color.

use gpui_kit::{
    App, Hsla,
    component::{Colorize as _, Theme, ThemeMode},
    rgb,
};

/// Dark mode with the tokens the first screen needs. Issue #40 brings the rest.
pub fn apply(cx: &mut App) {
    let background: Hsla = rgb(0x000000).into();
    let card: Hsla = rgb(0x1e1e1e).into();
    let ink: Hsla = rgb(0xffffff).into();
    let border: Hsla = rgb(0x3a3a3a).into();
    let accent: Hsla = rgb(0x0059d1).into();

    Theme::change(ThemeMode::Dark, None, cx);
    Theme::update(cx, |theme| {
        theme.background = background;
        theme.foreground = ink;
        theme.group_box = card;
        theme.group_box_foreground = ink;
        theme.title_bar = card;
        theme.title_bar_border = border;
        theme.muted_foreground = rgb(0xa3a3a3).into();
        theme.border = border;
        theme.input = border;
        theme.button_primary = accent;
        theme.button_primary_foreground = ink;
        theme.button_primary_hover = accent.lighten(0.1);
        theme.button_primary_active = accent.darken(0.1);
        theme.ring = rgb(0x0091ff).into();
        theme.danger = rgb(0xff6b6d).into();
    });
}
