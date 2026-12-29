use gpui_kit::{
    App, Context, IntoElement, ParentElement as _, SharedString, Styled as _, Window,
    component::{
        ActiveTheme as _, IndexPath,
        list::{ListDelegate, ListState},
    },
    div,
};
use ui::{Row, TextStyles as _};

/// Its name, a detail and its amount.
type Movement = (&'static str, &'static str, &'static str);

const DAYS: [(&str, &[Movement]); 4] = [
    ("24 de diciembre", &[("Supermercado", "Comida", "−52,30 €")]),
    ("23 de diciembre", &[("Cena con Ana", "Ocio", "−60,00 €")]),
    (
        "22 de diciembre",
        &[
            ("Gasolina", "Transporte", "−42,00 €"),
            ("Pendiente de confirmar", "No se puede abrir", "−18,50 €"),
        ],
    ),
    (
        "20 de diciembre",
        &[("Extra de Navidad", "Ingreso", "+150,00 €")],
    ),
];

#[derive(Default)]
pub struct Movements {
    selected: Option<IndexPath>,
}

impl Movements {
    fn at(ix: IndexPath) -> Option<Movement> {
        DAYS.get(ix.section)?.1.get(ix.row).copied()
    }
}

impl ListDelegate for Movements {
    type Item = Row;

    fn sections_count(&self, _: &App) -> usize {
        DAYS.len()
    }

    fn items_count(&self, section: usize, _: &App) -> usize {
        DAYS.get(section)
            .map_or(0, |(_, movements)| movements.len())
    }

    fn is_item_disabled(&self, ix: IndexPath, _: &App) -> bool {
        Self::at(ix).is_some_and(|(title, ..)| title == "Pendiente de confirmar")
    }

    fn item_accessibility_label(&self, ix: IndexPath, _: &App) -> Option<SharedString> {
        Self::at(ix).map(|(title, detail, value)| format!("{title}, {detail}, {value}").into())
    }

    fn render_section_header(
        &mut self,
        section: usize,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<impl IntoElement> {
        let (day, _) = DAYS.get(section)?;
        Some(
            div()
                .px_3()
                .pt_2()
                .pb_1()
                .text_note()
                .text_color(cx.theme().muted_foreground)
                .child(*day),
        )
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<Row> {
        let (title, detail, value) = Self::at(ix)?;
        Some(Row::new(title, title, detail, value).disabled(self.is_item_disabled(ix, cx)))
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) {
        self.selected = ix;
        cx.notify();
    }
}
