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

pub fn primary(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    with_line_for_the_focus_ring(regular(id, label).primary())
}

pub fn outline(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    regular(id, label)
}

pub fn danger(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Button {
    regular(id, label)
        .custom(
            ButtonCustomVariant::new(cx)
                .foreground(color::DANGER.into())
                .hover(color::DANGER_HOVER.into())
                .active(color::DANGER_PRESSED.into()),
        )
        .border_1()
        .border_color(color::BUTTON_BORDER)
}

pub fn small(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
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

/// Has no fill, border or size at rest. The caller gives it a size and a content.
pub fn bare(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Button {
    let button = Button::new(id)
        .accessibility_label(label)
        .custom(
            ButtonCustomVariant::new(cx)
                .hover(color::FILL.into())
                .active(color::FILL_PRESSED.into()),
        )
        .rounded(radius::ROUND);
    with_line_for_the_focus_ring(button)
}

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
        .child(button.when(failed, |button| {
            button.border_1().border_color(cx.theme().danger)
        }))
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

fn with_line_for_the_focus_ring(button: Button) -> Button {
    button.border_1()
}
