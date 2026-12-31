//! The glass pill that shows what is available, takes a quick entry and gives notices.

use std::{mem, time::Duration};

use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, AppContext as _, Context, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Task, TestSupportExt as _, Window,
    component::{
        Icon, IconName, StyledExt as _, h_flex,
        input::{InputEvent, InputState},
        live_region::LiveRegion,
    },
    div, px,
};
use ui::{
    Field, TextStyles as _, button, glass,
    tokens::{color, radius},
};

use super::Shell;

pub(super) const NOTICE_TIME: Duration = Duration::from_secs(8);
const FADE: Duration = Duration::from_millis(150);

pub(super) enum Island {
    Closed,
    Entry(Entry),
    Notice(Notice),
}

pub(super) struct Entry {
    text: Entity<InputState>,
    error: Option<&'static str>,
    back_to: Option<FocusHandle>,
    _on_enter: Subscription,
}

pub(super) struct Notice {
    written: SharedString,
    _closing: Task<()>,
}

impl Shell {
    pub(super) fn open_entry(
        &mut self,
        written: SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Island::Entry(entry) = &self.island {
            entry.text.update(cx, |text, cx| text.focus(window, cx));
            return;
        }
        let back_to = window.focused(cx);
        let text = cx.new(|cx| InputState::new(window, cx).placeholder("45 supermercado"));
        text.update(cx, |text, cx| {
            text.insert(written, window, cx);
            text.focus(window, cx);
        });
        let on_enter = cx.subscribe_in(&text, window, |this, _, event, window, cx| {
            if let InputEvent::PressEnter { .. } = event {
                this.submit_entry(window, cx);
            }
        });
        self.island = Island::Entry(Entry {
            text,
            error: None,
            back_to,
            _on_enter: on_enter,
        });
        cx.notify();
    }

    fn submit_entry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Island::Entry(entry) = &mut self.island else {
            return;
        };
        cx.notify();
        let written = entry.text.read(cx).value();
        if written.trim().is_empty() {
            entry.error = Some("Escribe el importe y el concepto.");
            entry.text.update(cx, |text, cx| text.focus(window, cx));
            return;
        }
        let notice = Island::Notice(Notice {
            written,
            _closing: Self::close_notice_later(window, cx),
        });
        self.replace_island(notice, window, cx);
    }

    fn undo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Island::Notice(notice) = &self.island {
            self.open_entry(notice.written.clone(), window, cx);
        }
    }

    pub(super) fn close_island(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.replace_island(Island::Closed, window, cx);
        cx.notify();
    }

    fn replace_island(&mut self, next: Island, window: &mut Window, cx: &mut Context<Self>) {
        let had_focus = self.island_focus.contains_focused(window, cx);
        if let Island::Entry(entry) = mem::replace(&mut self.island, next)
            && let Some(back_to) = entry.back_to
            && had_focus
        {
            window.focus(&back_to, cx);
        }
    }

    pub(super) fn on_focus_leaves_island(&mut self, window: &Window, cx: &mut Context<Self>) {
        if let Island::Notice(notice) = &mut self.island {
            notice._closing = Self::close_notice_later(window, cx);
        }
    }

    fn close_notice_later(window: &Window, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(NOTICE_TIME).await;
            // It fails only when the window is gone, and the notice with it.
            let _ = this.update_in(cx, |this, window, cx| {
                if !this.island_focus.contains_focused(window, cx) {
                    this.close_island(window, cx);
                }
            });
        })
    }

    pub(super) fn render_island(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (state, content) = match &self.island {
            Island::Closed => ("showing-available", self.render_available(cx)),
            Island::Entry(entry) => ("showing-entry", Self::render_entry(entry, cx)),
            Island::Notice(_) => ("showing-notice", Self::render_notice(cx)),
        };
        div()
            .id("island")
            .test_support()
            .track_focus(&self.island_focus)
            // A click between two controls must not take the focus from the text.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .occlude()
            .rounded(radius::CARD)
            .border_1()
            .border_color(color::GLASS_BORDER)
            .bg(glass(cx))
            .child(content)
            .with_animation(state, Animation::new(FADE), |island, shown| {
                island.opacity(shown)
            })
    }

    fn render_available(&self, cx: &mut Context<Self>) -> AnyElement {
        let label = "Disponible de ejemplo";
        let amount = "695,00 €";
        let accessible_label = format!("{label} {amount}. Apuntar un gasto");
        button::bare("available", accessible_label, cx)
            .track_focus(&self.available_focus)
            .h(px(42.))
            .px_4()
            .child(
                h_flex()
                    .gap_2()
                    .text_body()
                    .child(label)
                    .child(div().font_semibold().equal_width_digits().child(amount))
                    .child(Icon::new(IconName::Plus)),
            )
            .on_click(cx.listener(|this, _, window, cx| this.open_entry("".into(), window, cx)))
            .into_any_element()
    }

    fn render_entry(entry: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let field = Field::text("entry", "Apunte rápido", &entry.text)
            .in_island()
            .error(entry.error);
        h_flex()
            .w(px(440.))
            .items_start()
            .gap_2()
            .p_2()
            .child(div().flex_1().min_w_0().pt_px().child(field))
            .child(
                button::primary("entry-submit", "Apuntar")
                    .on_click(cx.listener(|this, _, window, cx| this.submit_entry(window, cx))),
            )
            .child(
                button::outline("entry-cancel", "Cancelar")
                    .on_click(cx.listener(|this, _, window, cx| this.close_island(window, cx))),
            )
            .into_any_element()
    }

    fn render_notice(cx: &mut Context<Self>) -> AnyElement {
        let text = "Todavía no se guarda ningún apunte.";
        h_flex()
            .gap_2()
            .p_2()
            .pl_4()
            .child(
                div()
                    .id("notice")
                    .test_support()
                    .aria_label(text)
                    .child(LiveRegion::new("message", text).text_body()),
            )
            .child(
                button::outline("notice-undo", "Deshacer")
                    .on_click(cx.listener(|this, _, window, cx| this.undo(window, cx))),
            )
            .child(
                button::bare("notice-close", "Cerrar el aviso", cx)
                    .icon(IconName::Close)
                    .size(px(38.))
                    .on_click(cx.listener(|this, _, window, cx| this.close_island(window, cx))),
            )
            .into_any_element()
    }
}
