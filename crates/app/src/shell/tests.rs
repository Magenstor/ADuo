use std::{prelude::v1::test, sync::Arc, time::Duration};

use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, AssetSource as _, Bounds, Context, ElementId, Hsla,
    IntoElement, MouseButton, Pixels, Render, Rgba, ScrollDelta, Size, TestAppContext, Window,
    component::WindowExt as _,
    div, point, px, size,
    test::{TestEventExt as _, TestWindowExt as _},
};
use ui::tokens::color;

use super::{Shell, island::NOTICE_TIME, section::Section};
use crate::{example::store::Store, icons::Icons, state::AppState};

const SECTIONS: [(&str, &str); 8] = [
    ("1", "Resumen"),
    ("2", "Movimientos"),
    ("3", "Bolsas"),
    ("4", "Presupuesto"),
    ("5", "Fijos"),
    ("6", "Deudas"),
    ("7", "Evolución"),
    ("8", "Ajustes"),
];
const SMALLEST: Size<Pixels> = size(px(1000.), px(600.));
const A_MOMENT: Duration = Duration::from_millis(100);

struct Screen {
    window: AnyWindowHandle,
}

impl Screen {
    async fn open(cx: &mut TestAppContext) -> Self {
        let opening = cx.update(|cx| {
            gpui_kit::init(cx);
            ui::theme::apply(cx);
            super::init(cx);
            cx.set_reduce_motion(true);
            let state = cx.new(|_| AppState::new(Arc::new(Store::new(Duration::ZERO))));
            gpui_kit::open_window(crate::window_options(cx), cx, |window, cx| {
                cx.new(|cx| Shell::new(state, window, cx))
            })
        });
        let (window, _) = opening.await.unwrap();
        let screen = Self { window };
        screen.update(cx, |window, _| window.activate_window());
        screen
    }

    fn update<R>(
        &self,
        cx: &mut TestAppContext,
        act: impl FnOnce(&mut Window, &mut App) -> R,
    ) -> R {
        let result = cx
            .update_window(self.window, |_, window, cx| {
                window.render_frame(cx);
                let result = act(window, cx);
                window.render_frame(cx);
                result
            })
            .unwrap();
        cx.run_until_parked();
        result
    }

    fn resize(&self, cx: &mut TestAppContext, size: Size<Pixels>) {
        cx.simulate_window_resize(self.window, size);
        cx.run_until_parked();
    }

    fn wait(&self, cx: &mut TestAppContext, time: Duration) {
        cx.executor().advance_clock(time);
        cx.run_until_parked();
    }

    fn write_an_entry(&self, cx: &mut TestAppContext, text: &str) {
        self.update(cx, |window, cx| {
            window.press("n", cx);
            window.input(text, cx);
            window.press("enter", cx);
        });
    }
}

fn section(window: &Window) -> String {
    window.find("title").value().unwrap_or_default().to_owned()
}

fn is_focused(window: &Window, id: &'static str) -> bool {
    window.find(id).focused() == Some(true)
}

fn shows(window: &Window, id: &'static str) -> bool {
    window.try_find(id).is_some()
}

#[gpui_kit::test]
async fn every_section_opens_with_its_key_and_with_a_click(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    let assert_open = |window: &Window, open: &str| {
        assert_eq!(section(window), open);
        for (_, name) in SECTIONS {
            assert_eq!(window.find(name).selected(), Some(name == open), "{name}");
        }
    };
    screen.update(cx, |window, cx| {
        assert_open(window, "Resumen");
        for (key, name) in SECTIONS.into_iter().rev() {
            window.press(key, cx);
            assert_open(window, name);
        }
        for (_, name) in SECTIONS.into_iter().rev() {
            window.click(name, cx);
            assert_open(window, name);
        }
    });
}

#[test]
fn every_section_has_an_icon_in_the_app() {
    for section in Section::ALL {
        let icon = Icons.load(&section.icon().path()).unwrap();
        assert!(icon.is_some(), "{}", section.name());
    }
}

#[gpui_kit::test]
async fn the_keys_do_nothing_while_typing(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.update(cx, |window, cx| {
        window.press("2", cx);
        window.click("concept", cx);
        for key in ["n", "1", "8"] {
            window.press(key, cx);
        }
        assert_eq!(window.find("concept").value(), Some("n18"));
        assert_eq!(section(window), "Movimientos");
        assert!(!shows(window, "entry"));

        window.click("available", cx);
        for key in ["4", "5", "n"] {
            window.press(key, cx);
        }
        assert_eq!(window.find("entry").value(), Some("45n"));
        assert_eq!(section(window), "Movimientos");
    });
}

#[gpui_kit::test]
async fn the_keys_work_after_a_field_leaves_the_screen(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.update(cx, |window, cx| {
        window.press("2", cx);
        window.click("concept", cx);
        window.click("Bolsas", cx);
    });
    screen.update(cx, |window, cx| {
        window.press("7", cx);
        assert_eq!(section(window), "Evolución");
    });
}

#[gpui_kit::test]
async fn escape_closes_the_entry_and_the_focus_goes_back(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.update(cx, |window, cx| {
        window.press("n", cx);
        assert!(is_focused(window, "entry"));
        window.press("escape", cx);
        assert!(!shows(window, "entry"));
        window.press("2", cx);
        assert_eq!(section(window), "Movimientos");

        window.click("concept", cx);
        window.click("available", cx);
        assert!(is_focused(window, "entry"));
        window.press("escape", cx);
        assert!(is_focused(window, "concept"));

        window.click("available", cx);
        window.click("entry-cancel", cx);
        assert!(is_focused(window, "concept"));
    });
}

#[gpui_kit::test]
async fn the_island_works_with_only_the_keyboard(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.update(cx, |window, cx| {
        window.press("2", cx);
        window.press("tab", cx);
        assert!(is_focused(window, "Resumen"), "Tab starts at the left");
        window.press("shift-tab", cx);
        assert!(is_focused(window, "available"));
        window.press("enter", cx);
        assert!(is_focused(window, "entry"));
        window.press("tab", cx);
        window.press("tab", cx);
        assert!(is_focused(window, "entry-cancel"));
        window.press("enter", cx);
        assert!(is_focused(window, "available"));
    });
}

#[gpui_kit::test]
async fn a_click_beside_the_text_does_not_take_the_focus(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.update(cx, |window, cx| {
        window.press("n", cx);
        window.click_at("island", point(px(4.), px(27.)), cx);
        window.press("4", cx);
        assert_eq!(window.find("entry").value(), Some("4"));
    });
}

#[gpui_kit::test]
async fn a_sent_entry_can_be_undone_and_nothing_says_it_was_saved(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    for send in ["enter", "click"] {
        screen.update(cx, |window, cx| {
            window.press("n", cx);
            window.input("45 cena", cx);
            match send {
                "enter" => window.press("enter", cx),
                _ => window.click("entry-submit", cx),
            }
        });
        screen.update(cx, |window, cx| {
            assert!(!shows(window, "entry"), "{send}");
            assert_eq!(
                window.find("notice").label(),
                Some("Todavía no se guarda ningún apunte.")
            );
            window.click("notice-undo", cx);
            assert!(is_focused(window, "entry"));
            assert_eq!(window.find("entry").value(), Some("45 cena"));
            window.press("s", cx);
            assert_eq!(window.find("entry").value(), Some("45 cenas"));
            window.press("escape", cx);
        });
    }
}

#[gpui_kit::test]
async fn a_second_order_to_open_the_entry_keeps_its_text(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.update(cx, |window, cx| {
        window.press("n", cx);
        window.input("45 cena", cx);
        window.press("tab", cx);
        window.press("n", cx);
        assert_eq!(window.find("entry").value(), Some("45 cena"));
        assert!(is_focused(window, "entry"));
    });
}

#[gpui_kit::test]
async fn an_empty_entry_says_what_to_write(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.write_an_entry(cx, "  ");
    screen.update(cx, |window, cx| {
        let entry = window.find("entry");
        let label = entry.label().unwrap_or_default();
        assert!(
            label.ends_with("Escribe el importe y el concepto."),
            "{label}"
        );
        assert!(is_focused(window, "entry"));
        window.input("45", cx);
        window.press("enter", cx);
    });
    screen.update(cx, |window, _| assert!(shows(window, "notice")));
}

#[gpui_kit::test]
async fn the_notice_closes_on_its_own(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.write_an_entry(cx, "45 cena");
    screen.wait(cx, NOTICE_TIME - A_MOMENT);
    screen.update(cx, |window, _| assert!(shows(window, "notice")));
    screen.wait(cx, A_MOMENT);
    screen.update(cx, |window, cx| {
        assert!(!shows(window, "notice"));
        window.press("3", cx);
        assert_eq!(section(window), "Bolsas");
    });
}

#[gpui_kit::test]
async fn the_notice_closes_on_its_own_when_the_focus_was_outside(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.update(cx, |window, cx| {
        window.press("n", cx);
        window.input("45 cena", cx);
        window.click("title", cx);
        assert!(!is_focused(window, "entry"));
        window.click("entry-submit", cx);
        assert!(shows(window, "notice"));
    });
    screen.wait(cx, NOTICE_TIME);
    screen.update(cx, |window, _| assert!(!shows(window, "notice")));
}

#[gpui_kit::test]
async fn the_notice_waits_while_the_focus_is_inside(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.write_an_entry(cx, "45 cena");
    screen.update(cx, |window, cx| {
        window.press("shift-tab", cx);
        assert!(is_focused(window, "notice-close"));
    });
    screen.wait(cx, NOTICE_TIME * 3);
    screen.update(cx, |window, cx| {
        assert!(shows(window, "notice"));
        window.press("shift-tab", cx);
        window.press("shift-tab", cx);
        assert!(!is_focused(window, "notice-undo"));
    });
    screen.wait(cx, NOTICE_TIME - A_MOMENT);
    screen.update(cx, |window, _| assert!(shows(window, "notice")));
    screen.wait(cx, A_MOMENT);
    screen.update(cx, |window, _| assert!(!shows(window, "notice")));
}

#[gpui_kit::test]
async fn escape_and_the_button_close_the_notice_at_once(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    for close in ["escape", "click", "keyboard"] {
        screen.write_an_entry(cx, "45 cena");
        screen.update(cx, |window, cx| match close {
            "escape" => window.press("escape", cx),
            "click" => window.click("notice-close", cx),
            _ => {
                window.press("shift-tab", cx);
                window.press("enter", cx);
            }
        });
        screen.update(cx, |window, cx| {
            assert!(!shows(window, "notice"), "{close}");
            window.press("1", cx);
            window.press("3", cx);
            assert_eq!(section(window), "Bolsas", "{close}");
        });
    }
}

#[gpui_kit::test]
async fn a_closed_notice_does_not_close_the_next_one(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.write_an_entry(cx, "45 cena");
    screen.wait(cx, NOTICE_TIME / 2);
    screen.update(cx, |window, cx| window.press("escape", cx));
    screen.write_an_entry(cx, "30 cine");
    screen.wait(cx, NOTICE_TIME - A_MOMENT);
    screen.update(cx, |window, _| assert!(shows(window, "notice")));
}

struct NoFields;

impl Render for NoFields {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

#[gpui_kit::test]
async fn the_keys_do_nothing_under_a_dialog(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.update(cx, |window, cx| {
        let form = cx.new(|_| NoFields);
        ui::dialog::open("Prueba", "Guardar", form, |_, _| true, window, cx);
    });
    screen.update(cx, |window, cx| {
        window.press("3", cx);
        window.press("n", cx);
        assert_eq!(section(window), "Resumen");
        assert!(!shows(window, "entry"));
        window.press("escape", cx);
    });
    screen.update(cx, |window, cx| {
        assert!(!window.has_active_dialog(cx));
        window.press("3", cx);
        assert_eq!(section(window), "Bolsas");
    });
}

#[gpui_kit::test]
async fn the_keys_work_after_a_dialog_whose_opener_is_gone(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.write_an_entry(cx, "45 cena");
    screen.update(cx, |window, cx| {
        window.press("shift-tab", cx);
        window.press("shift-tab", cx);
        assert!(is_focused(window, "notice-undo"));
        let form = cx.new(|_| NoFields);
        ui::dialog::open("Prueba", "Guardar", form, |_, _| true, window, cx);
    });
    screen.wait(cx, NOTICE_TIME * 2);
    screen.update(cx, |window, cx| {
        assert!(!shows(window, "notice"));
        window.press("escape", cx);
    });
    screen.wait(cx, A_MOMENT * 10);
    screen.update(cx, |window, cx| {
        window.press("4", cx);
        assert_eq!(section(window), "Presupuesto");
    });
}

#[gpui_kit::test]
async fn the_island_moves_down_in_a_narrow_window(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.resize(cx, size(px(1240.), px(800.)));
    screen.update(cx, |window, cx| {
        let (island, title) = (window.find("island"), window.find("title"));
        let off_line = island.bounds().center().y - title.bounds().center().y;
        assert!(off_line.abs() <= px(1.), "{off_line:?}");
        window.press("2", cx);
        window.press("n", cx);
        assert_apart(window, &["title", "island"]);
        window.press("escape", cx);
    });
    screen.resize(cx, size(px(1239.), px(800.)));
    screen.update(cx, |window, _| {
        let island = window.find("island").bounds();
        assert_eq!(island.bottom(), px(780.));
    });
}

fn assert_apart(window: &Window, ids: &[&'static str]) {
    for (ix, first) in ids.iter().enumerate() {
        for second in &ids[ix + 1..] {
            let (a, b) = (window.find(*first), window.find(*second));
            assert!(
                !a.bounds().intersects(&b.bounds()),
                "{first} is over {second}"
            );
        }
    }
}

fn assert_inside(window: &Window, outer: Bounds<Pixels>, ids: &[&'static str]) {
    for id in ids {
        let inner = window.find(*id).bounds();
        assert!(inner.is_contained_within(&outer), "{id} is cut");
        assert!(!inner.is_empty(), "{id} is empty");
    }
}

#[gpui_kit::test]
async fn nothing_is_cut_or_overlaps_in_the_smallest_window(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.resize(cx, SMALLEST);
    let assert_frame = |window: &Window, island_parts: &[&'static str]| {
        let whole = Bounds::new(point(px(0.), px(0.)), SMALLEST);
        assert_inside(window, whole, &["sidebar", "title", "island"]);
        assert_apart(window, &["sidebar", "title", "island"]);
        assert_inside(window, window.find("island").bounds(), island_parts);
        assert_apart(window, island_parts);
        let mut sidebar_parts = SECTIONS.map(|(_, name)| name).to_vec();
        sidebar_parts.push("sidebar-note");
        assert_inside(window, window.find("sidebar").bounds(), &sidebar_parts);
        assert_apart(window, &sidebar_parts);
    };
    let entry_parts = ["entry", "entry-submit", "entry-cancel"];
    screen.update(cx, |window, cx| {
        assert_frame(window, &["available"]);
        window.press("n", cx);
        assert_frame(window, &entry_parts);
        window.press("enter", cx);
    });
    screen.update(cx, |window, cx| {
        assert_frame(window, &entry_parts);
        let error = window.find((ElementId::from("entry"), "error")).bounds();
        assert!(error.is_contained_within(&window.find("island").bounds()));
        window.input("45 cena", cx);
        window.press("enter", cx);
    });
    screen.update(cx, |window, _| {
        assert_frame(window, &["notice", "notice-undo", "notice-close"]);
    });
}

#[gpui_kit::test]
async fn the_end_of_the_content_scrolls_clear_of_the_island(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    let shorter_than_the_content = size(px(1000.), px(400.));
    screen.resize(cx, shorter_than_the_content);
    screen.update(cx, |window, cx| {
        window.press("2", cx);
        window.press("n", cx);
        window.press("enter", cx);
    });
    screen.update(cx, |window, cx| {
        let down = ScrollDelta::Pixels(point(px(0.), px(-2000.)));
        window.scroll("title", down, cx);
        window.render_frame(cx);
        let card_padding = px(24.);
        let end = window.find("expenses-empty").bounds().bottom() + card_padding;
        let island = window.find("island").bounds();
        assert!(end <= island.top(), "{end:?} is under {island:?}");
    });
}

#[gpui_kit::test]
#[should_panic(expected = "not implemented")]
async fn a_drag_on_the_empty_top_moves_the_window(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.resize(cx, size(px(1360.), px(900.)));
    screen.update(cx, |window, cx| {
        let empty = point(px(1300.), px(30.));
        window.drag(empty, empty + point(px(40.), px(0.)), cx);
    });
}

#[gpui_kit::test]
async fn a_drag_on_the_island_does_not_move_the_window(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.resize(cx, size(px(1360.), px(900.)));
    screen.write_an_entry(cx, "45 cena");
    screen.update(cx, |window, cx| {
        let text = window.find("notice").bounds().center();
        // The test window panics if anything asks to move it.
        window.drag(text, text + point(px(40.), px(0.)), cx);
    });
}

#[gpui_kit::test]
async fn a_drag_on_content_under_the_top_strip_does_not_move_the_window(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.resize(cx, size(px(1000.), px(180.)));
    screen.update(cx, |window, cx| {
        window.press("2", cx);
        let to_the_strip = px(30.) - window.find("expenses-empty").bounds().center().y;
        let up = ScrollDelta::Pixels(point(px(0.), to_the_strip));
        window.scroll("title", up, cx);
        window.render_frame(cx);
        let card = window.find("expenses-empty").bounds().center();
        assert!(card.y > px(0.) && card.y < px(60.), "{card:?}");
        // The test window panics if anything asks to move it.
        window.drag(card, card + point(px(40.), px(0.)), cx);
    });
}

#[gpui_kit::test]
async fn a_click_on_the_island_does_not_reach_the_button_behind(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    let island_over_the_button = size(px(800.), px(270.));
    screen.resize(cx, island_over_the_button);
    screen.update(cx, |window, cx| {
        window.press("2", cx);
        window.press("n", cx);
        let button = window.find("save").bounds().center();
        assert!(window.find("island").bounds().contains(&button));
        window.pointer_down(button, MouseButton::Left, cx);
        window.pointer_up(button, MouseButton::Left, cx);
        assert_eq!(window.find("save-status").label(), Some("Listo"));
    });
}

#[gpui_kit::test]
async fn the_invented_amount_says_so(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    screen.update(cx, |window, _| {
        let available = window.find("available");
        let label = available.label().unwrap_or_default();
        assert!(
            label.contains("ejemplo") && label.contains("695,00 €"),
            "{label}"
        );
    });
}

fn paints(window: &Window, id: &'static str, fill: Rgba) -> bool {
    let place = window.find(id).bounds().scale(window.scale_factor());
    window
        .painted_quads()
        .iter()
        .any(|quad| quad.bounds == place && quad.background == Hsla::from(fill).into())
}

#[gpui_kit::test]
async fn the_island_fades_in_unless_motion_is_reduced(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    for reduce in [true, false] {
        screen.update(cx, |window, cx| {
            cx.set_reduce_motion(reduce);
            window.press("n", cx);
            assert_eq!(paints(window, "island", color::GLASS), reduce);
            window.press("escape", cx);
        });
    }
}

#[gpui_kit::test]
async fn the_glass_is_solid_with_reduce_transparency(cx: &mut TestAppContext) {
    let screen = Screen::open(cx).await;
    for (reduce, fill) in [(false, color::GLASS), (true, color::MENU)] {
        screen.update(cx, |_, cx| {
            ui::accessibility::reduce_transparency(reduce, cx)
        });
        screen.update(cx, |window, _| {
            assert!(paints(window, "sidebar", fill));
            assert!(paints(window, "island", fill));
        });
    }
}
