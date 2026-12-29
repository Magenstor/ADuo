use std::rc::Rc;

use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    base::{self, SwitchThumb, SwitchTrack},
    component::{StyledExt as _, ThemeStyled as _, v_flex},
    div,
    prelude::FluentBuilder as _,
    px, rems,
};

use crate::{TextStyles as _, error_message, field::spoken_label, tokens::color};

type OnChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// Built on the unstyled switch of gpui-kit: the styled one fixes its size and has no hover,
/// pressed or error.
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    label: SharedString,
    checked: bool,
    disabled: bool,
    error: Option<SharedString>,
    on_change: OnChange,
}

impl Switch {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        checked: bool,
        on_change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            checked,
            disabled: false,
            error: None,
            on_change: Rc::new(on_change),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self {
        self.error = error.map(Into::into);
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let focused = focus.is_focused(window) && window.last_input_was_keyboard();
        let (track, thumb) = if self.checked {
            (color::POTS[0], color::INK)
        } else {
            (color::RULE, color::MUTED)
        };
        let border = if self.error.is_some() {
            color::DANGER
        } else {
            color::MUTED
        };
        let group = SharedString::from(format!("{}-switch", self.id));
        let on_change = self.on_change;

        let track = SwitchTrack::new((self.id.clone(), "track"))
            .checked(self.checked)
            .disabled(self.disabled)
            .flex()
            .flex_none()
            .items_center()
            .w(rems(3.25))
            .h_7()
            .p(px(2.))
            .rounded_full()
            .border_1()
            .border_color(border)
            .bg(track)
            .when(self.checked, |track| track.justify_end())
            .when(self.disabled, |track| track.opacity(0.5))
            .when(!self.disabled, |track| {
                track
                    .group_hover(group.clone(), |track| track.opacity(0.85))
                    .group_active(group.clone(), |track| track.opacity(0.7))
            })
            .when(focused, |track| track.focus_ring_style(window, cx))
            .child(
                SwitchThumb::new(self.checked)
                    .w(rems(1.875))
                    .h_full()
                    .rounded_full()
                    .bg(thumb),
            );
        let control = base::Switch::new(self.id.clone())
            .checked(self.checked)
            .disabled(self.disabled)
            .accessibility_label(spoken_label(&self.label, self.error.as_ref()))
            .track_focus(&focus)
            .on_change(move |checked, _, window, cx| on_change(&checked, window, cx))
            .group(group)
            .h_flex()
            .gap_2()
            .text_note()
            .when(self.disabled, |control| control.text_color(color::MUTED))
            .child(track)
            .child(div().child(self.label));
        v_flex().items_start().gap_1().child(control).children(
            self.error
                .map(|error| error_message((self.id, "error"), error)),
        )
    }
}
