//! Every piece of `ui` on one page, to look at it while developing. All its data is invented.
//!
//! Only debug builds have it. Open it with ⇧⌘P.

mod expense_form;
mod movements;
#[cfg(test)]
mod tests;

use gpui_kit::{
    App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, KeyBinding,
    ParentElement as _, Render, Rgba, Styled as _, TestSupportExt as _, TitlebarOptions, Window,
    WindowBounds, WindowOptions, actions,
    component::{
        ActiveTheme as _, Disableable as _, IndexPath, TitleBar, empty::EmptyContent, h_flex,
        input::InputState, list::ListState, scroll::ScrollableElement as _, select::SelectState,
        v_flex,
    },
    div, px, size,
};
use ui::{
    Column, Field, Progress, Switch, TextStyles as _, button, card, card_title, empty, list,
    loading, table, tokens::color,
};

use expense_form::ExpenseForm;
use movements::Movements;

pub const TITLE: &str = "ADuo · Piezas";

actions!(gallery, [OpenGallery]);

pub fn init(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("cmd-shift-p", OpenGallery, None)]);
    cx.on_action(|_: &OpenGallery, cx| {
        gpui_kit::open_window(window_options(cx), cx, |window, cx| {
            cx.new(|cx| Gallery::new(window, cx))
        })
        .detach();
    });
}

fn window_options(cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, size(px(1360.), px(900.)), cx)),
        titlebar: Some(TitlebarOptions {
            title: Some(TITLE.into()),
            ..TitleBar::title_bar_options()
        }),
        ..TitleBar::window_options()
    }
}

pub struct Gallery {
    empty_text: Entity<InputState>,
    filled_text: Entity<InputState>,
    wrong_text: Entity<InputState>,
    category: Entity<SelectState<Vec<&'static str>>>,
    wrong_category: Entity<SelectState<Vec<&'static str>>>,
    movements: Entity<ListState<Movements>>,
    asks_touch_id: bool,
}

impl Gallery {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            empty_text: cx.new(|cx| InputState::new(window, cx).placeholder("Concepto o etiqueta")),
            filled_text: cx.new(|cx| InputState::new(window, cx).default_value("Librería")),
            wrong_text: cx.new(|cx| InputState::new(window, cx).placeholder("12,50")),
            category: cx.new(|cx| {
                let categories = vec!["Comida", "Ocio", "Transporte", "Hogar"];
                SelectState::new(categories, Some(IndexPath::new(0)), window, cx)
            }),
            wrong_category: cx.new(|cx| SelectState::new(vec!["Comida", "Ocio"], None, window, cx)),
            movements: cx.new(|cx| ListState::new(Movements::default(), window, cx)),
            asks_touch_id: true,
        }
    }

    fn set_asks_touch_id(&mut self, checked: &bool, _: &mut Window, cx: &mut Context<Self>) {
        self.asks_touch_id = *checked;
        cx.notify();
    }

    fn render_buttons(cx: &App) -> impl IntoElement {
        let row = || h_flex().flex_wrap().gap_2();
        card("buttons")
            .child(card_title("Botones"))
            .child(
                row()
                    .child(
                        button::primary("new-expense", "Nuevo gasto")
                            .on_click(|_, window, cx| ExpenseForm::open(window, cx)),
                    )
                    .child(button::outline("outline", "Bloquear ahora").on_click(|_, _, _| {}))
                    .child(button::danger("danger", "Borrar movimiento", cx).on_click(|_, _, _| {}))
                    .child(button::quiet("quiet", "Quitar").on_click(|_, _, _| {})),
            )
            .child(
                row()
                    .child(button::primary("primary-disabled", "Nuevo gasto").disabled(true))
                    .child(button::outline("outline-disabled", "Bloquear ahora").disabled(true))
                    .child(
                        button::danger("danger-disabled", "Borrar movimiento", cx).disabled(true),
                    )
                    .child(button::quiet("quiet-disabled", "Quitar").disabled(true)),
            )
            .child(
                row()
                    .items_start()
                    .child(button::with_error(
                        button::primary("primary-failed", "Guardar gasto").on_click(|_, _, _| {}),
                        "primary-error",
                        Some("No se ha guardado. Inténtalo otra vez.".into()),
                        cx,
                    ))
                    .child(button::primary("primary-loading", "Guardar gasto").loading(true)),
            )
    }

    fn render_fields(&self) -> impl IntoElement {
        card("fields").child(card_title("Campos")).child(
            div()
                .grid()
                .grid_cols(2)
                .gap_x_3p5()
                .gap_y_4()
                .child(Field::text("text", "Buscar", &self.empty_text))
                .child(Field::select("select", "Categoría", &self.category))
                .child(Field::text("text-disabled", "Buscar", &self.filled_text).disabled(true))
                .child(Field::select("select-disabled", "Categoría", &self.category).disabled(true))
                .child(
                    Field::text("text-error", "Importe", &self.wrong_text).error(Some(
                        "Escribe un importe mayor que cero, por ejemplo 12,50.",
                    )),
                )
                .child(
                    Field::select("select-error", "Categoría", &self.wrong_category)
                        .error(Some("Elige una categoría.")),
                ),
        )
    }

    fn render_switches(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let checked = self.asks_touch_id;
        let label = "Pedir Touch ID al abrir";
        card("switches")
            .child(card_title("Interruptores"))
            .child(Switch::new(
                "switch",
                label,
                checked,
                cx.listener(Self::set_asks_touch_id),
            ))
            .child(
                h_flex()
                    .gap_6()
                    .child(Switch::new("switch-on", "Encendido", true, |_, _, _| {}).disabled(true))
                    .child(
                        Switch::new("switch-off", "Apagado", false, |_, _, _| {}).disabled(true),
                    ),
            )
            .child(
                Switch::new(
                    "switch-error",
                    label,
                    checked,
                    cx.listener(Self::set_asks_touch_id),
                )
                .error(Some("Este Mac no tiene Touch ID. Usa la contraseña.")),
            )
    }

    fn render_table() -> impl IntoElement {
        let columns = [
            Column::text("Categoría"),
            Column::text("Del límite"),
            Column::amount("Gastado"),
            Column::amount("Límite"),
        ];
        let rows: [(&str, f32, Rgba, &str, &str); 4] = [
            ("Comida", 78.1, color::POTS[0], "312,40 €", "400,00 €"),
            ("Ocio", 96.5, color::WARNING, "96,50 €", "100,00 €"),
            ("Transporte", 70., color::POTS[1], "84,00 €", "120,00 €"),
            ("Hogar", 73.6, color::POTS[2], "58,90 €", "80,00 €"),
        ];
        let rows = rows.map(|(name, percent, color, spent, limit)| {
            vec![
                name.into_any_element(),
                Progress::new(format!("spent-{name}"), name, percent, color).into_any_element(),
                spent.into_any_element(),
                limit.into_any_element(),
            ]
        });
        card("table")
            .child(card_title("Tabla y barra"))
            .child(table("budgets", "Gasto por categoría", &columns, rows))
    }

    fn render_states() -> impl IntoElement {
        card("states")
            .child(card_title("Vacío y cargando"))
            .child(
                div().id("empty").test_support().child(
                    empty(
                        "Todavía no hay movimientos",
                        "Apunta tu primer gasto para verlo aquí.",
                    )
                    .content(
                        EmptyContent::new().child(
                            button::outline("empty-action", "Apuntar un gasto")
                                .on_click(|_, window, cx| ExpenseForm::open(window, cx)),
                        ),
                    ),
                ),
            )
            .child(loading("loading", "Cargando los movimientos…"))
    }

    fn render_texts(cx: &App) -> impl IntoElement {
        card("texts")
            .child(
                div()
                    .text_figure()
                    .line_height(gpui_kit::relative(1.))
                    .child("695,00 €"),
            )
            .child(div().text_title().child("Título"))
            .child(div().text_section().child("Sección"))
            .child(div().text_body().child("Texto"))
            .child(
                div()
                    .text_note()
                    .text_color(cx.theme().muted_foreground)
                    .child("Nota"),
            )
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let column = || v_flex().flex_1().min_w_0().gap_6();
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .text_body()
            .child(TitleBar::new())
            .child(
                div().flex_1().min_h_0().overflow_y_scrollbar().child(
                    h_flex()
                        .items_start()
                        .gap_6()
                        .p_8()
                        .child(
                            column()
                                .child(Self::render_buttons(cx))
                                .child(self.render_fields())
                                .child(self.render_switches(cx))
                                .child(Self::render_texts(cx)),
                        )
                        .child(
                            column()
                                .child(div().h(px(432.)).child(list(&self.movements, window, cx)))
                                .child(Self::render_table())
                                .child(Self::render_states()),
                        ),
                ),
            )
    }
}
