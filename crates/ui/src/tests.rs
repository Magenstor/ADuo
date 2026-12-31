use std::prelude::v1::test;

use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Background, Bounds, Context, ElementId, Entity, Hsla,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Render, Rgba,
    Styled as _, TestAppContext, TestSupportExt as _, Window, WindowBounds, WindowOptions,
    component::{
        Disableable as _, IndexPath, WindowExt as _,
        button::Button,
        input::InputState,
        list::{ListDelegate, ListState},
        select::SelectState,
        v_flex,
    },
    div, point, px, size,
    test::{TestEventExt as _, TestWindowExt as _},
};

use crate::{Field, Row, Switch, accessibility, button, dialog, list, theme, tokens::color};

const AA: f32 = 4.5;

fn over(top: Rgba, bottom: Rgba) -> Rgba {
    let mix = |top_part: f32, bottom_part: f32| top_part * top.a + bottom_part * (1. - top.a);
    Rgba {
        r: mix(top.r, bottom.r),
        g: mix(top.g, bottom.g),
        b: mix(top.b, bottom.b),
        a: 1.,
    }
}

fn wcag_contrast(text: Rgba, background: Rgba) -> f32 {
    let linear = |part: f32| {
        if part <= 0.04045 {
            part / 12.92
        } else {
            ((part + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance =
        |c: Rgba| 0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b) + 0.05;
    let (text, background) = (luminance(text), luminance(background));
    text.max(background) / text.min(background)
}

#[test]
fn contrast_matches_the_known_values_of_wcag() {
    assert!((wcag_contrast(color::INK, color::WINDOW) - 21.).abs() < 0.01);
    let gray = Rgba {
        r: 118. / 255.,
        g: 118. / 255.,
        b: 118. / 255.,
        a: 1.,
    };
    assert!((wcag_contrast(gray, color::INK) - 4.54).abs() < 0.01);
}

#[test]
fn every_text_reaches_aa_on_every_surface_it_uses() {
    let glass_over_white_text = over(color::GLASS, over(color::SCRIM, color::INK));
    let surfaces = [
        ("window", color::WINDOW),
        ("card", color::CARD),
        ("menu", color::MENU),
        ("glass", glass_over_white_text),
    ];
    let mut pairs = Vec::new();
    for (name, surface) in surfaces {
        for (text, ink) in [
            ("ink", color::INK),
            ("muted", color::MUTED),
            ("danger", color::DANGER),
        ] {
            pairs.push((text, ink, name, surface));
        }
    }
    for (name, surface) in [("window", color::WINDOW), ("card", color::CARD)] {
        for fill in [color::FILL, color::FILL_HOVER, color::FILL_PRESSED] {
            pairs.push(("muted on a fill", color::MUTED, name, over(fill, surface)));
            pairs.push(("ink on a fill", color::INK, name, over(fill, surface)));
        }
    }
    for fill in [
        color::FILL_ON_GLASS,
        color::FILL_ON_GLASS_HOVER,
        color::FILL_ON_GLASS_PRESSED,
    ] {
        pairs.push(("muted in a field", color::MUTED, "glass", fill));
    }
    let floating_over_white_text = over(color::GLASS, color::INK);
    for fill in [
        color::CLEAR,
        color::FILL,
        color::FILL_HOVER,
        color::FILL_PRESSED,
    ] {
        let surface = over(fill, floating_over_white_text);
        pairs.push(("ink", color::INK, "the sidebar and the island", surface));
    }
    pairs.push(("muted", color::MUTED, "the light", color::LIGHT));
    let menu_row = over(color::FILL, color::MENU);
    pairs.push(("muted", color::MUTED, "a menu row", menu_row));
    for fill in [color::DANGER_HOVER, color::DANGER_PRESSED] {
        pairs.push(("danger", color::DANGER, "a delete button", fill));
    }
    for fill in [color::ACCENT, color::ACCENT_HOVER, color::ACCENT_PRESSED] {
        pairs.push(("ink", color::INK, "accent", fill));
    }

    for (text, ink, name, surface) in pairs {
        let ratio = wcag_contrast(ink, surface);
        assert!(ratio >= AA, "{text} on {name}: {ratio:.2}");
    }
}

struct Things;

impl ListDelegate for Things {
    type Item = Row;

    fn items_count(&self, _: usize, _: &App) -> usize {
        3
    }

    fn is_item_disabled(&self, ix: IndexPath, _: &App) -> bool {
        ix.row == 1
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<Row> {
        let row = Row::new(("row", ix.row), "Cena", "Ocio", "−60,00 €");
        Some(row.disabled(self.is_item_disabled(ix, cx)))
    }

    fn set_selected_index(
        &mut self,
        _: Option<IndexPath>,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) {
        cx.notify();
    }
}

struct Pieces {
    text: Entity<InputState>,
    select: Entity<SelectState<Vec<&'static str>>>,
    things: Entity<ListState<Things>>,
    checked: bool,
}

type Build = fn(&'static str, &App) -> Button;

const BUTTONS: [(&str, &str, &str, Build); 4] = [
    ("primary", "primary-off", "primary-bad", |id, _| {
        button::primary(id, "Guardar")
    }),
    ("outline", "outline-off", "outline-bad", |id, _| {
        button::outline(id, "Guardar")
    }),
    ("danger", "danger-off", "danger-bad", |id, cx| {
        button::danger(id, "Guardar", cx)
    }),
    ("small", "small-off", "small-bad", |id, _| {
        button::small(id, "Guardar")
    }),
];

const CONTROLS: [&str; 7] = [
    "primary", "outline", "danger", "small", "text", "select", "switch",
];

const ERROR: Option<&str> = Some("Falta algo.");

impl Render for Pieces {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let buttons = BUTTONS.map(|(id, off, bad, build)| {
            let error = ERROR.map(Into::into);
            div()
                .flex()
                .gap_4()
                .child(build(id, cx).on_click(|_, _, _| {}))
                .child(build(off, cx).disabled(true))
                .child(button::with_error(
                    build(bad, cx),
                    (bad, 0_usize),
                    error,
                    cx,
                ))
        });
        let toggle = |id: &'static str, cx: &mut Context<Self>| {
            let checked = self.checked;
            Switch::new(
                id,
                "Avisar",
                checked,
                cx.listener(|this, checked: &bool, _, cx| {
                    this.checked = *checked;
                    cx.notify();
                }),
            )
        };
        v_flex()
            .size_full()
            .gap_4()
            .p_4()
            .children(buttons)
            .child(Field::text("text", "Texto", &self.text))
            .child(Field::text("text-off", "Texto", &self.text).disabled(true))
            .child(Field::text("text-bad", "Texto", &self.text).error(ERROR))
            .child(Field::select("select", "Opción", &self.select))
            .child(Field::select("select-off", "Opción", &self.select).disabled(true))
            .child(Field::select("select-bad", "Opción", &self.select).error(ERROR))
            .child(toggle("switch", cx))
            .child(toggle("switch-off", cx).disabled(true))
            .child(toggle("switch-bad", cx).error(ERROR))
            .child(
                div()
                    .id("things")
                    .test_support()
                    .h_48()
                    .flex_none()
                    .child(list(&self.things, window, cx)),
            )
    }
}

impl Pieces {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            text: cx.new(|cx| InputState::new(window, cx)),
            select: cx.new(|cx| {
                SelectState::new(vec!["Uno", "Dos"], Some(IndexPath::new(0)), window, cx)
            }),
            things: cx.new(|cx| ListState::new(Things, window, cx)),
            checked: false,
        }
    }
}

struct Screen {
    window: AnyWindowHandle,
}

impl Screen {
    async fn open<V: Render>(
        cx: &mut TestAppContext,
        build: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
    ) -> Self {
        let opening = cx.update(|cx| {
            gpui_kit::init(cx);
            theme::apply(cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    point(px(0.), px(0.)),
                    size(px(1360.), px(1100.)),
                ))),
                ..WindowOptions::default()
            };
            gpui_kit::open_window(options, cx, |window, cx| cx.new(|cx| build(window, cx)))
        });
        let (window, _) = opening.await.unwrap();
        cx.run_until_parked();
        Self { window }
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
}

/// Fill and border of the shapes of one control. It leaves out the focus ring and the caret, which
/// also change on a click.
fn surfaces(window: &Window, id: impl Into<ElementId>) -> Vec<(Background, Hsla)> {
    let scale = window.scale_factor();
    let control = window.find(id).bounds().scale(scale);
    let shortest = px(20.).scale(scale);
    window
        .painted_quads()
        .into_iter()
        .filter(|quad| {
            quad.bounds.size.height >= shortest
                && control.contains(&quad.bounds.center())
                && quad.bounds.size.height <= control.size.height
        })
        .map(|quad| (quad.background, quad.border_color))
        .collect()
}

fn fills(window: &Window, id: impl Into<ElementId>) -> Vec<Background> {
    let surfaces = surfaces(window, id);
    surfaces.into_iter().map(|(fill, _)| fill).collect()
}

fn painted_shapes(window: &Window) -> String {
    format!("{:?}", window.painted_quads())
}

#[gpui_kit::test]
async fn every_control_shows_hover_pressed_and_focus(cx: &mut TestAppContext) {
    let screen = Screen::open(cx, Pieces::new).await;
    let away = point(px(1355.), px(1095.));
    screen.update(cx, |window, cx| {
        window.pointer_move(away, None, cx);
        window.render_frame(cx);
        let nothing_focused = painted_shapes(window);

        let row = ElementId::from(format!("list-item-{}", IndexPath::new(0)));
        for id in CONTROLS.map(ElementId::from).into_iter().chain([row]) {
            let id = || id.clone();
            let rest = fills(window, id());
            let center = window.find(id()).bounds().center();
            window.pointer_move(center, None, cx);
            window.render_frame(cx);
            let hover = fills(window, id());
            assert_ne!(
                hover,
                rest,
                "{:?} looks the same with the pointer over it",
                id()
            );

            window.pointer_down(center, MouseButton::Left, cx);
            window.render_frame(cx);
            let pressed = fills(window, id());
            assert_ne!(pressed, rest, "{:?} looks the same when pressed", id());
            assert_ne!(
                pressed,
                hover,
                "{:?} looks the same pressed and hovered",
                id()
            );
            if ["text", "select"].map(ElementId::from).contains(&id()) {
                // The focus that comes with the click adds shapes of its own.
                let expected = Hsla::from(color::FILL_PRESSED).into();
                assert!(pressed.contains(&expected), "{:?} is not pressed", id());
            }
            window.pointer_move(away, Some(MouseButton::Left), cx);
            window.pointer_up(away, MouseButton::Left, cx);
            window.blur(cx);
            window.render_frame(cx);
        }

        let mut reached = Vec::new();
        for _ in 0..20 {
            window.press("tab", cx);
            window.render_frame(cx);
            for off in CONTROLS.map(|id| format!("{id}-off")) {
                assert_ne!(window.find(off.clone()).focused(), Some(true), "{off}");
            }
            for id in CONTROLS {
                if window.find(id).focused() == Some(true) && !reached.contains(&id) {
                    assert_ne!(
                        painted_shapes(window),
                        nothing_focused,
                        "{id} looks the same with the focus"
                    );
                    reached.push(id);
                }
            }
        }
        assert_eq!(reached, CONTROLS, "Tab reaches every control in order");
    });
}

#[gpui_kit::test]
async fn disabled_and_wrong_controls_look_and_read_so(cx: &mut TestAppContext) {
    let screen = Screen::open(cx, Pieces::new).await;
    screen.update(cx, |window, _| {
        for id in CONTROLS {
            let off = format!("{id}-off");
            assert_eq!(window.find(off.clone()).disabled(), Some(true), "{id}");
            let only_its_text_dims = ["danger", "small", "select"].contains(&id);
            assert!(
                only_its_text_dims || surfaces(window, off) != surfaces(window, id),
                "{id}"
            );

            let has_red_border = |id: String| {
                let red = Hsla::from(color::DANGER);
                surfaces(window, id)
                    .iter()
                    .any(|(_, border)| *border == red)
            };
            assert!(has_red_border(format!("{id}-bad")), "{id}");
            assert!(!has_red_border(id.into()), "{id}");
        }
        for (_, _, bad, _) in BUTTONS {
            assert_eq!(window.find((bad, 0_usize)).label(), ERROR, "{bad}");
        }
        for bad in ["text-bad", "select-bad", "switch-bad"] {
            let message = window.find((ElementId::from(bad), "error"));
            assert_eq!(message.label(), ERROR, "{bad}");
            let control = window.find(bad).label().unwrap_or_default().to_owned();
            assert!(control.ends_with("Falta algo."), "{control}");
        }
    });
}

#[gpui_kit::test]
async fn a_disabled_text_field_takes_no_text(cx: &mut TestAppContext) {
    let screen = Screen::open(cx, Pieces::new).await;
    screen.update(cx, |window, cx| {
        window.click("text-off", cx);
        window.input("Ana", cx);
        window.render_frame(cx);
        assert_ne!(window.find("text").value(), Some("Ana"));
        window.click("text", cx);
        window.input("Ana", cx);
        window.render_frame(cx);
        assert_eq!(window.find("text").value(), Some("Ana"));
    });
}

#[gpui_kit::test]
async fn a_disabled_switch_does_not_change(cx: &mut TestAppContext) {
    let screen = Screen::open(cx, Pieces::new).await;
    screen.update(cx, |window, cx| {
        window.click("switch-off", cx);
        window.render_frame(cx);
        assert_eq!(window.find("switch").checked(), Some(false));
        window.click("switch", cx);
        window.render_frame(cx);
        assert_eq!(window.find("switch").checked(), Some(true));
    });
}

#[gpui_kit::test]
async fn the_arrows_walk_the_list_and_skip_disabled_rows(cx: &mut TestAppContext) {
    let screen = Screen::open(cx, Pieces::new).await;
    let selected = |window: &Window| {
        [0, 1, 2].map(|row| {
            let id = format!("list-item-{}", IndexPath::new(row));
            window.find(id).selected() == Some(true)
        })
    };
    screen.update(cx, |window, cx| {
        let rest = painted_shapes(window);
        focus_the_last_piece(window, cx);
        assert_ne!(
            painted_shapes(window),
            rest,
            "the list looks the same with the focus"
        );

        for expected in [[true, false, false], [false, false, true]] {
            window.press("down", cx);
            window.render_frame(cx);
            assert_eq!(selected(window), expected);
        }
        window.press("up", cx);
        window.render_frame(cx);
        assert_eq!(selected(window), [true, false, false]);
    });
}

fn focus_the_last_piece(window: &mut Window, cx: &mut App) {
    window.press("shift-tab", cx);
    window.render_frame(cx);
}

struct Form {
    name: Entity<InputState>,
    error: Option<&'static str>,
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        dialog::fields([Field::text("name", "Nombre", &self.name).error(self.error)])
    }
}

struct Opener;

impl Render for Opener {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .child(button::outline("before", "Antes").on_click(|_, _, _| {}))
            .child(button::outline("open", "Abrir").on_click(|_, window, cx| {
                let name = cx.new(|cx| InputState::new(window, cx));
                let form = cx.new(|_| Form {
                    name: name.clone(),
                    error: None,
                });
                let submitted = form.clone();
                dialog::open(
                    "Prueba",
                    "Guardar",
                    form,
                    move |_, cx| {
                        submitted.update(cx, |form, cx| {
                            let is_empty = form.name.read(cx).value().is_empty();
                            form.error = is_empty.then_some("Escribe un nombre.");
                            cx.notify();
                            !is_empty
                        })
                    },
                    window,
                    cx,
                );
                name.update(cx, |name, cx| name.focus(window, cx));
            }))
    }
}

async fn open_dialog_with_the_keyboard(cx: &mut TestAppContext) -> Screen {
    let screen = Screen::open(cx, |_, _| Opener).await;
    screen.update(cx, |window, cx| {
        window.press("tab", cx);
        window.press("tab", cx);
        assert_eq!(window.find("open").focused(), Some(true));
        window.press("enter", cx);
    });
    screen.update(cx, |window, cx| {
        assert!(window.has_active_dialog(cx));
        window.pointer_down(point(px(5.), px(1000.)), MouseButton::Left, cx);
        window.pointer_up(point(px(5.), px(1000.)), MouseButton::Left, cx);
        assert!(
            window.has_active_dialog(cx),
            "a click outside loses the text"
        );
        assert_eq!(window.find("name").focused(), Some(true));
    });
    screen
}

#[gpui_kit::test]
async fn the_dialog_keeps_the_focus_and_gives_it_back(cx: &mut TestAppContext) {
    let screen = open_dialog_with_the_keyboard(cx).await;
    let inside = ["name", "dialog-submit", "dialog-cancel"];
    for key in ["tab", "shift-tab"] {
        for _ in 0..7 {
            screen.update(cx, |window, cx| {
                window.press(key, cx);
                window.render_frame(cx);
                let focused = |id: &&'static str| window.find(*id).focused() == Some(true);
                assert!(inside.iter().any(focused), "{key} left the dialog");
            });
        }
    }
    screen.update(cx, |window, cx| window.press("escape", cx));
    screen.update(cx, |window, cx| {
        assert!(!window.has_active_dialog(cx));
        assert_eq!(window.find("open").focused(), Some(true));
    });
}

#[gpui_kit::test]
async fn the_dialog_closes_only_when_the_form_is_right(cx: &mut TestAppContext) {
    for submit in ["enter", "click"] {
        let screen = open_dialog_with_the_keyboard(cx).await;
        let send = |window: &mut Window, cx: &mut App| match submit {
            "enter" => window.press("enter", cx),
            _ => window.click("dialog-submit", cx),
        };
        screen.update(cx, send);
        screen.update(cx, |window, cx| {
            assert!(window.has_active_dialog(cx), "{submit}");
            let message = window.find((ElementId::from("name"), "error"));
            assert_eq!(message.label(), Some("Escribe un nombre."));
            window.click("name", cx);
            window.input("Ana", cx);
        });
        screen.update(cx, send);
        screen.update(cx, |window, cx| {
            assert!(!window.has_active_dialog(cx), "{submit}");
        });
    }
}

#[gpui_kit::test]
async fn the_glass_is_solid_with_reduce_transparency(cx: &mut TestAppContext) {
    let screen = open_dialog_with_the_keyboard(cx).await;
    screen.update(cx, |_, cx| cx.set_reduce_motion(true));
    let paints = |window: &Window, fill: Rgba| {
        let fill = Hsla::from(fill).into();
        window
            .painted_quads()
            .iter()
            .any(|quad| quad.background == fill)
    };
    screen.update(cx, |window, _| {
        assert!(paints(window, color::GLASS));
        assert!(!paints(window, color::MENU));
    });
    screen.update(cx, |_, cx| accessibility::reduce_transparency(true, cx));
    screen.update(cx, |window, _| {
        assert!(paints(window, color::MENU));
        assert!(!paints(window, color::GLASS));
    });
}

#[test]
fn a_disabled_row_reads_as_unavailable() {
    let row = || Row::new("row", "Cena", "Ocio", "−60,00 €");
    assert_eq!(row().accessibility_label(), "Cena, Ocio, −60,00 €");
    assert_eq!(
        row().disabled(true).accessibility_label(),
        "Cena, Ocio, −60,00 €, no disponible"
    );
}
