use gpui_kit::{
    App, ElementId, Entity, Focusable as _, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window,
    component::{
        Selectable, StyledExt as _, ThemeStyled as _, h_flex,
        list::{List, ListDelegate, ListItem, ListState},
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px, relative, rems,
};

use crate::{
    TextStyles as _,
    tokens::{color, radius},
};

const BORDER: Pixels = px(1.);

pub fn list<D: ListDelegate>(
    state: &Entity<ListState<D>>,
    window: &Window,
    cx: &App,
) -> impl IntoElement + use<D> {
    let focus = state.focus_handle(cx);
    let focused = focus.is_focused(window) && window.last_input_was_keyboard();
    div()
        // gpui-kit leaves its list out of the Tab order.
        .track_focus(&focus.tab_stop(true))
        .size_full()
        .p(radius::LIST_INSET - BORDER)
        .rounded(radius::CARD)
        .border(BORDER)
        .border_color(color::CARD)
        .bg(color::CARD)
        .when(focused, |card| card.focus_ring_style(window, cx))
        .child(List::new(state))
}

#[derive(IntoElement)]
pub struct Row {
    id: ElementId,
    title: SharedString,
    detail: SharedString,
    value: SharedString,
    selected: bool,
    disabled: bool,
}

impl Row {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        detail: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            detail: detail.into(),
            value: value.into(),
            selected: false,
            disabled: false,
        }
    }

    /// What assistive technology reads. gpui-kit asks the delegate for it and does not say when a
    /// row is disabled.
    pub fn accessibility_label(&self) -> SharedString {
        let Self {
            title,
            detail,
            value,
            ..
        } = self;
        let state = if self.disabled { ", no disponible" } else { "" };
        format!("{title}, {detail}, {value}{state}").into()
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Selectable for Row {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl RenderOnce for Row {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let detail = if self.selected {
            color::INK
        } else {
            color::MUTED
        };
        let reacts = !self.selected && !self.disabled;
        ListItem::new(self.id)
            .selected(self.selected)
            .disabled(self.disabled)
            .h(rems(3.25))
            .rounded(radius::CARD - radius::LIST_INSET)
            .when(reacts, |row| row.active(|row| row.bg(color::FILL_PRESSED)))
            .child(
                h_flex()
                    .justify_between()
                    .gap_3()
                    .text_body()
                    .line_height(relative(1.35))
                    .child(
                        v_flex()
                            .min_w_0()
                            .child(div().truncate().child(self.title))
                            .child(
                                div()
                                    .truncate()
                                    .text_note()
                                    .text_color(detail)
                                    .child(self.detail),
                            ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .font_medium()
                            .equal_width_digits()
                            .child(self.value),
                    ),
            )
    }
}
