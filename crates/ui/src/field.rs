use gpui_kit::{
    AnyElement, App, ElementId, Entity, Hsla, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, RenderOnce, Rgba, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window,
    base::A11yDisabledExt as _,
    component::{
        Icon, IconName, Sizable as _, h_flex,
        input::{Input, InputState},
        live_region::LiveRegion,
        searchable_list::{SearchableListDelegate, SearchableListItem},
        select::{Select, SelectState},
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
};

use crate::{
    TextStyles as _,
    tokens::{color, radius},
};

type Control = Box<dyn FnOnce(SharedString, bool, Hsla, &App) -> AnyElement>;

/// The components of gpui-kit only know rest, focus and disabled. The frame around them adds
/// hover, pressed and error.
#[derive(IntoElement)]
pub struct Field {
    id: ElementId,
    label: SharedString,
    control: Control,
    error: Option<SharedString>,
    disabled: bool,
    place: Place,
}

#[derive(Clone, Copy, PartialEq)]
enum Place {
    Page,
    Dialog,
    Island,
}

impl Field {
    pub fn text(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<InputState>,
    ) -> Self {
        let (id, state) = (id.into(), state.clone());
        Self::new(
            id.clone(),
            label.into(),
            move |spoken_label, disabled, border, cx| {
                if disabled {
                    return disabled_text(id, spoken_label, &state, border, cx).into_any_element();
                }
                Input::new(&state)
                    .id(id)
                    .aria_label(spoken_label)
                    .h_9()
                    .px_3()
                    .bg(color::CLEAR)
                    .border_color(border)
                    .into_any_element()
            },
        )
    }

    pub fn select<D>(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<SelectState<D>>,
    ) -> Self
    where
        D: SearchableListDelegate + 'static,
        <D::Item as SearchableListItem>::Value: PartialEq + Clone,
    {
        let (id, state) = (id.into(), state.clone());
        Self::new(
            id.clone(),
            label.into(),
            move |spoken_label, disabled, border, _| {
                Select::new(&state)
                    .id(id)
                    .accessibility_label(spoken_label)
                    .disabled(disabled)
                    .h_9()
                    .px_3()
                    .bg(color::CLEAR)
                    .border_color(border)
                    .into_any_element()
            },
        )
    }

    fn new(
        id: ElementId,
        label: SharedString,
        control: impl FnOnce(SharedString, bool, Hsla, &App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id,
            label,
            control: Box::new(control),
            error: None,
            disabled: false,
            place: Place::Page,
        }
    }

    pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(crate) fn in_dialog(mut self) -> Self {
        self.place = Place::Dialog;
        self
    }

    /// The label is only spoken, and the error is white: nothing darkens what is behind the island.
    pub fn in_island(mut self) -> Self {
        self.place = Place::Island;
        self
    }
}

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (fill, hover, pressed) = if self.place == Place::Page {
            (color::FILL, color::FILL_HOVER, color::FILL_PRESSED)
        } else {
            (
                color::FILL_ON_GLASS,
                color::FILL_ON_GLASS_HOVER,
                color::FILL_ON_GLASS_PRESSED,
            )
        };
        let error_ink = if self.place == Place::Island {
            color::INK
        } else {
            color::DANGER
        };
        let border = if self.error.is_some() {
            color::DANGER
        } else {
            color::RULE
        };
        let spoken_label = spoken_label(&self.label, self.error.as_ref());
        // The control inside stops the mouse press, so `active` never paints here.
        let is_pressed = window.use_keyed_state((self.id.clone(), "pressed"), cx, |_, _| false);
        let set_pressed = |value| {
            let is_pressed = is_pressed.clone();
            move |cx: &mut App| {
                is_pressed.update(cx, |is_pressed, cx| {
                    *is_pressed = value;
                    cx.notify();
                });
            }
        };
        let (press, release, release_out) =
            (set_pressed(true), set_pressed(false), set_pressed(false));
        let (fill, hover) = if *is_pressed.read(cx) {
            (pressed, pressed)
        } else {
            (fill, hover)
        };
        v_flex()
            .w_full()
            .gap_1()
            .when(self.place != Place::Island, |field| {
                field.child(div().text_note().text_color(color::MUTED).child(self.label))
            })
            .child(
                div()
                    .id((self.id.clone(), "frame"))
                    .w_full()
                    .rounded(radius::CONTROL)
                    .bg(fill)
                    .when(!self.disabled, |frame| {
                        frame
                            .hover(|frame| frame.bg(hover))
                            .capture_any_mouse_down(move |_, _, cx| press(cx))
                            .capture_any_mouse_up(move |_, _, cx| release(cx))
                            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| release_out(cx))
                    })
                    .child((self.control)(
                        spoken_label,
                        self.disabled,
                        border.into(),
                        cx,
                    )),
            )
            .children(
                self.error
                    .map(|error| error_in((self.id, "error"), error, error_ink)),
            )
    }
}

/// The disabled input of gpui-kit still takes the focus and does not say that it is disabled.
fn disabled_text(
    id: ElementId,
    label: SharedString,
    state: &Entity<InputState>,
    border: Hsla,
    cx: &App,
) -> impl IntoElement {
    let value = state.read(cx).value();
    h_flex()
        .id(id)
        .test_support()
        .role(Role::TextInput)
        .aria_label(label)
        .aria_value(value.clone())
        .h_9()
        .px_3()
        .rounded(radius::CONTROL)
        .border_1()
        .border_color(border)
        .text_control()
        .text_color(color::MUTED)
        .opacity(0.5)
        .child(div().truncate().child(value))
        .a11y_disabled(true)
}

/// Repeats the error when the focus comes back to the control.
pub(crate) fn spoken_label(label: &SharedString, error: Option<&SharedString>) -> SharedString {
    error.map_or_else(|| label.clone(), |error| format!("{label}. {error}").into())
}

pub fn error_message(id: impl Into<ElementId>, error: impl Into<SharedString>) -> impl IntoElement {
    error_in(id, error.into(), color::DANGER)
}

fn error_in(id: impl Into<ElementId>, error: SharedString, ink: Rgba) -> impl IntoElement {
    h_flex()
        .id(id)
        .test_support()
        .aria_label(error.clone())
        .items_start()
        .gap_1()
        .text_note()
        .text_color(ink)
        .child(
            div()
                .pt_1()
                .text_color(color::DANGER)
                .child(Icon::new(IconName::CircleX).xsmall()),
        )
        .child(LiveRegion::new("message", error).assertive().min_w_0())
}
