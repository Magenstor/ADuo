use gpui_kit::{
    AnyElement, App, ElementId, Entity, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window,
    base::A11yDisabledExt as _,
    component::{
        Icon, IconName, Sizable as _, h_flex,
        input::{Input, InputState},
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

type Control = Box<dyn FnOnce(bool, Hsla, &App) -> AnyElement>;

/// A label, its control and what is wrong with it.
///
/// The components of gpui-kit only know rest, focus and disabled. The frame around them adds
/// hover, pressed and error.
#[derive(IntoElement)]
pub struct Field {
    id: ElementId,
    label: SharedString,
    control: Control,
    error: Option<SharedString>,
    disabled: bool,
    on_glass: bool,
}

impl Field {
    pub fn text(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<InputState>,
    ) -> Self {
        let (id, label, state) = (id.into(), label.into(), state.clone());
        Self::new(id.clone(), label.clone(), move |disabled, border, cx| {
            if disabled {
                return disabled_text(id, label, &state, border, cx).into_any_element();
            }
            Input::new(&state)
                .id(id)
                .aria_label(label)
                .h_9()
                .px_3()
                .bg(color::CLEAR)
                .border_color(border)
                .into_any_element()
        })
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
        let (id, label, state) = (id.into(), label.into(), state.clone());
        Self::new(id.clone(), label.clone(), move |disabled, border, _| {
            Select::new(&state)
                .id(id)
                .accessibility_label(label)
                .disabled(disabled)
                .h_9()
                .px_3()
                .bg(color::CLEAR)
                .border_color(border)
                .into_any_element()
        })
    }

    fn new(
        id: ElementId,
        label: SharedString,
        control: impl FnOnce(bool, Hsla, &App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id,
            label,
            control: Box::new(control),
            error: None,
            disabled: false,
            on_glass: false,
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

    pub(crate) fn on_glass(mut self) -> Self {
        self.on_glass = true;
        self
    }
}

impl RenderOnce for Field {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (fill, hover, pressed) = if self.on_glass {
            (
                color::FILL_ON_GLASS,
                color::FILL_ON_GLASS_HOVER,
                color::FILL_ON_GLASS_PRESSED,
            )
        } else {
            (color::FILL, color::FILL_HOVER, color::FILL_PRESSED)
        };
        let border = if self.error.is_some() {
            color::DANGER
        } else {
            color::RULE
        };
        v_flex()
            .w_full()
            .gap_1()
            .child(div().text_note().text_color(color::MUTED).child(self.label))
            .child(
                div()
                    .id((self.id.clone(), "frame"))
                    .w_full()
                    .rounded(radius::CONTROL)
                    .bg(fill)
                    .when(!self.disabled, |frame| {
                        frame
                            .hover(|frame| frame.bg(hover))
                            .active(|frame| frame.bg(pressed))
                    })
                    .child((self.control)(self.disabled, border.into(), cx)),
            )
            .children(
                self.error
                    .map(|error| error_message((self.id, "error"), error)),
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

/// Says what is wrong and how to fix it, next to the control it is about.
pub fn error_message(id: impl Into<ElementId>, error: impl Into<SharedString>) -> impl IntoElement {
    let error = error.into();
    h_flex()
        .id(id)
        .test_support()
        .role(Role::Alert)
        .aria_label(error.clone())
        .items_start()
        .gap_1()
        .text_note()
        .text_color(color::DANGER)
        .child(div().pt_1().child(Icon::new(IconName::CircleX).xsmall()))
        .child(div().min_w_0().child(error))
}
