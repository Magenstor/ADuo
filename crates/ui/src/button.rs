//! Buttons. Each one is a gpui-kit button, so it keeps its own states and builders.

use gpui_kit::{
    App, ElementId, IntoElement, ParentElement as _, SharedString, Styled as _,
    component::{
        ActiveTheme as _, StyledExt as _,
        button::{Button, ButtonCustomVariant, ButtonVariants as _},
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    rems,
};

use crate::{
    TextStyles as _, error_message,
    tokens::{color, radius},
};

/// The one action a screen or a dialog is for.
pub fn primary(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    regular(id, label)
        .primary()
        // The fill alone would hide most of the focus ring, which tints this border.
        .border_1()
}

pub fn outline(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    regular(id, label)
}

/// Deletes something.
pub fn danger(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Button {
    regular(id, label)
        .custom(
            ButtonCustomVariant::new(cx)
                .foreground(color::DANGER.into())
                .hover(color::FILL.into())
                .active(color::FILL_PRESSED.into()),
        )
        .border_1()
        .border_color(color::BUTTON_BORDER)
}

/// A small action inside a row or a card.
pub fn quiet(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    let label = label.into();
    Button::new(id)
        .secondary()
        .accessibility_label(label.clone())
        .child(div().text_note().child(label))
        .rounded(radius::ROUND)
        .h(rems(1.875))
        .px_2()
        .font_semibold()
}

/// Shows under a button why its action failed.
pub fn with_error(
    button: Button,
    id: impl Into<ElementId>,
    error: Option<SharedString>,
    cx: &App,
) -> impl IntoElement {
    let failed = error.is_some();
    v_flex()
        .items_start()
        .gap_1()
        .child(button.when(failed, |button| button.border_color(cx.theme().danger)))
        .children(error.map(|error| error_message(id, error)))
}

fn regular(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    Button::new(id)
        .label(label)
        .rounded(radius::ROUND)
        .h(rems(2.375))
        .px_3p5()
        .font_semibold()
}
