//! Gives the components of gpui-kit the approved look.

use gpui_kit::{
    App,
    component::{Theme, ThemeMode, set_locale},
};

use crate::tokens::{color, radius};

/// Call it once, after `gpui_kit::init`.
pub fn apply(cx: &mut App) {
    set_locale("es");
    Theme::change(ThemeMode::Dark, None, cx);
    Theme::update(cx, |theme| {
        theme.radius = radius::CONTROL;
        theme.radius_lg = radius::DIALOG;

        theme.background = color::WINDOW.into();
        theme.foreground = color::INK.into();
        theme.muted = color::FILL.into();
        theme.muted_foreground = color::MUTED.into();
        theme.border = color::RULE.into();
        theme.input = color::BUTTON_BORDER.into();
        theme.ring = color::FOCUS.into();
        theme.caret = color::INK.into();
        theme.overlay = color::SCRIM.into();
        theme.skeleton = color::FILL_HOVER.into();
        theme.title_bar = color::WINDOW.into();
        theme.title_bar_border = color::WINDOW.into();

        theme.primary = color::ACCENT.into();
        theme.primary_hover = color::ACCENT_HOVER.into();
        theme.primary_active = color::ACCENT_PRESSED.into();
        theme.primary_foreground = color::INK.into();
        theme.button_primary = color::ACCENT.into();
        theme.button_primary_hover = color::ACCENT_HOVER.into();
        theme.button_primary_active = color::ACCENT_PRESSED.into();
        theme.button_primary_foreground = color::INK.into();

        theme.button = theme.transparent;
        theme.button_hover = color::FILL.into();
        theme.button_active = color::FILL_PRESSED.into();
        theme.button_foreground = color::INK.into();

        theme.secondary = color::FILL.into();
        theme.secondary_hover = color::FILL_HOVER.into();
        theme.secondary_active = color::FILL_PRESSED.into();
        theme.secondary_foreground = color::INK.into();
        theme.button_secondary = color::FILL.into();
        theme.button_secondary_hover = color::FILL_HOVER.into();
        theme.button_secondary_active = color::FILL_PRESSED.into();
        theme.button_secondary_foreground = color::INK.into();

        theme.accent = color::FILL.into();
        theme.accent_foreground = color::INK.into();
        theme.popover = color::MENU.into();
        theme.popover_foreground = color::INK.into();
        theme.group_box = color::CARD.into();
        theme.group_box_foreground = color::INK.into();

        theme.colors.list = theme.transparent;
        theme.list_hover = color::FILL.into();
        theme.list_active = color::ACCENT.into();
        theme.list_active_border = color::ACCENT.into();
        theme.table = theme.transparent;
        theme.table_head = theme.transparent;
        theme.table_head_foreground = color::MUTED.into();
        theme.table_row_border = color::RULE.into();

        theme.danger = color::DANGER.into();
        theme.warning = color::WARNING.into();
        [theme.chart_1, theme.chart_2, theme.chart_3, theme.chart_4] = color::POTS.map(Into::into);
    });
}
