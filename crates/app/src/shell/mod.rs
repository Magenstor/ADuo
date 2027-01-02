mod island;
mod section;
#[cfg(test)]
mod tests;

use gpui_kit::{
    Action, AnyElement, App, AppContext as _, BoxShadow, Context, ElementId, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, KeyBinding, ParentElement as _, Pixels, Render, Role,
    StatefulInteractiveElement as _, Styled as _, Subscription, TestSupportExt as _, Window,
    actions,
    component::{
        Icon, Selectable as _, TitleBar, WindowExt as _, h_flex, label::Label,
        scroll::ScrollableElement as _, v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px,
};
use ui::{
    TextStyles as _, button, empty, glass,
    tokens::{color, radius},
};

#[cfg(feature = "driver")]
use crate::frames::{LongList, MeasureFrames};
use crate::{example::view::ExampleView, state::AppState};
use island::Island;
use section::Section;

const SIDEBAR_END: Pixels = px(252.);
const CONTENT_MARGIN: Pixels = px(32.);
const ISLAND_FITS_BESIDE_TITLE: Pixels = px(1240.);

#[derive(Clone, PartialEq, Debug, Action)]
#[action(namespace = shell, no_json)]
struct GoTo(Section);

actions!(shell, [NewEntry, CloseIsland]);

pub fn init(cx: &mut App) {
    let outside_a_field = Some("Shell && !Input");
    cx.bind_keys(
        Section::ALL.map(|section| KeyBinding::new(section.key(), GoTo(section), outside_a_field)),
    );
    cx.bind_keys([
        KeyBinding::new("n", NewEntry, outside_a_field),
        KeyBinding::new("escape", CloseIsland, Some("Shell")),
    ]);
}

pub struct Shell {
    section: Section,
    island: Island,
    example: Entity<ExampleView>,
    focus: FocusHandle,
    island_focus: FocusHandle,
    available_button_focus: FocusHandle,
    #[cfg(feature = "driver")]
    long_list: Option<Entity<LongList>>,
    _subscriptions: [Subscription; 2],
}

impl Shell {
    pub fn new(state: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        let island_focus = cx.focus_handle();
        // Without a focused element no key reaches the shell.
        window.focus(&focus, cx);
        let subscriptions = [
            cx.on_focus_lost(window, Self::on_focus_lost),
            cx.on_focus_out(&island_focus, window, |this, _, window, cx| {
                this.on_focus_leaves_island(window, cx);
            }),
        ];
        Self {
            section: Section::Summary,
            island: Island::Closed,
            example: cx.new(|cx| ExampleView::new(state, window, cx)),
            focus,
            island_focus,
            available_button_focus: cx.focus_handle(),
            #[cfg(feature = "driver")]
            long_list: None,
            _subscriptions: subscriptions,
        }
    }

    fn on_focus_lost(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let was_inside = window
            .focus_lost_restore_target(cx)
            .is_some_and(|parent| self.focus.contains(&parent, window));
        // A closed dialog gives the focus back on its own, unless its opener is gone.
        if was_inside || !window.has_active_dialog(cx) {
            window.focus(&self.focus, cx);
        }
    }

    fn go_to(&mut self, section: Section, cx: &mut Context<Self>) {
        self.section = section;
        cx.notify();
    }

    fn render_sidebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let after_the_traffic_lights = if window.is_fullscreen() {
            px(12.)
        } else {
            px(72.)
        };
        let rows = Section::ALL.map(|section| {
            let is_current = section == self.section;
            button::bare(section.name(), section.name(), cx)
                .selected(is_current)
                .aria_selected(is_current)
                .w_full()
                .h_10()
                .px_3()
                .rounded(radius::CARD - radius::LIST_INSET)
                .when(is_current, |row| row.bg(color::ACCENT))
                .child(
                    h_flex()
                        .w_full()
                        .gap_3()
                        .text_body()
                        .child(Icon::new(section.icon()))
                        .child(section.name()),
                )
                .on_click(cx.listener(move |this, _, _, cx| this.go_to(section, cx)))
        });
        v_flex()
            .id("sidebar")
            .test_support()
            .role(Role::Navigation)
            .aria_label("Secciones")
            .absolute()
            .top_3()
            .bottom_3()
            .left_3()
            .w(SIDEBAR_END - px(12.))
            .p_3()
            .rounded(radius::SIDEBAR)
            .border_1()
            .border_color(color::GLASS_BORDER)
            .bg(glass(cx))
            .child(
                h_flex()
                    .h_11()
                    .flex_none()
                    .pb_3()
                    .pl(after_the_traffic_lights)
                    .text_section()
                    .child("ADuo"),
            )
            .child(v_flex().gap_0p5().children(rows))
            .child(
                div()
                    .id("sidebar-note")
                    .test_support()
                    .mt_auto()
                    .p_3()
                    .text_note()
                    .child("Datos inventados. Pulsa N para apuntar un gasto."),
            )
    }

    fn render_page(&self, is_wide: bool) -> AnyElement {
        #[cfg(feature = "driver")]
        if let Some(long_list) = &self.long_list {
            return long_list.clone().into_any_element();
        }
        v_flex()
            .size_full()
            .overflow_y_scrollbar()
            .id((ElementId::from("content"), self.section.name()))
            .gap_8()
            .px(CONTENT_MARGIN)
            .pt_8()
            .pb(if is_wide { px(32.) } else { px(136.) })
            .child(h_flex().child(Label::new(self.section.name()).id("title").text_title()))
            .child(
                // Otherwise the title bar behind takes the clicks on scrolled content.
                div()
                    .block_mouse_except_scroll()
                    .child(self.render_section()),
            )
            .into_any_element()
    }

    fn render_section(&self) -> AnyElement {
        match self.section {
            Section::Movements => self.example.clone().into_any_element(),
            Section::Summary
            | Section::Pots
            | Section::Budget
            | Section::Recurring
            | Section::Debts
            | Section::Trends
            | Section::Settings => empty(
                "Todavía no hay nada aquí",
                "Esta sección llegará en una próxima versión.",
            )
            .into_any_element(),
        }
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_wide = window.viewport_size().width >= ISLAND_FITS_BESIDE_TITLE;
        div()
            .id("shell")
            .key_context("Shell")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, GoTo(section): &GoTo, _, cx| this.go_to(*section, cx)))
            .on_action(cx.listener(|this, _: &NewEntry, window, cx| {
                this.open_entry("".into(), window, cx);
            }))
            .on_action(
                cx.listener(|this, _: &CloseIsland, window, cx| this.close_island(window, cx)),
            )
            .map(|shell| {
                #[cfg(feature = "driver")]
                let shell = shell.on_action(cx.listener(|this, _: &MeasureFrames, window, cx| {
                    this.long_list = Some(cx.new(|cx| LongList::new(window, cx)));
                    cx.notify();
                }));
                shell
            })
            .relative()
            .size_full()
            .bg(color::WINDOW)
            .text_color(color::INK)
            .text_body()
            .child(light())
            .child(
                TitleBar::new()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(60.))
                    .bg(color::CLEAR)
                    .border_b_0(),
            )
            .child(self.render_sidebar(window, cx))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(SIDEBAR_END)
                    .right_0()
                    .child(self.render_page(is_wide)),
            )
            .child(
                h_flex()
                    .absolute()
                    .left(SIDEBAR_END + CONTENT_MARGIN)
                    .right(CONTENT_MARGIN)
                    .justify_center()
                    .map(|line| {
                        if is_wide {
                            line.top_5()
                        } else {
                            line.bottom_5()
                        }
                    })
                    .child(self.render_island(cx)),
            )
    }
}

/// The blur of a box above the window: gpui has no radial gradient.
fn light() -> impl IntoElement {
    let glow = BoxShadow::new(px(0.), px(0.), color::LIGHT.into()).blur_radius(px(130.));
    div()
        .absolute()
        .top(px(-400.))
        .left(SIDEBAR_END + px(132.))
        .right(px(132.))
        .h(px(570.))
        .shadow(vec![glow])
}
