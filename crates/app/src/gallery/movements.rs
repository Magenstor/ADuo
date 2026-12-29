use gpui_kit::{
    App, Context, IntoElement, ParentElement as _, SharedString, Styled as _, Window,
    component::{
        ActiveTheme as _, IndexPath,
        list::{ListDelegate, ListState},
    },
    div,
};
use ui::{Row, TextStyles as _};

#[derive(Clone, Copy)]
struct Movement {
    title: &'static str,
    detail: &'static str,
    amount: &'static str,
    is_disabled: bool,
}

const fn movement(title: &'static str, detail: &'static str, amount: &'static str) -> Movement {
    Movement {
        title,
        detail,
        amount,
        is_disabled: false,
    }
}

const DAYS: [(&str, &[Movement]); 4] = [
    (
        "24 de diciembre",
        &[movement("Supermercado", "Comida", "−52,30 €")],
    ),
    (
        "23 de diciembre",
        &[movement("Cena con Ana", "Ocio", "−60,00 €")],
    ),
    (
        "22 de diciembre",
        &[
            movement("Gasolina", "Transporte", "−42,00 €"),
            Movement {
                is_disabled: true,
                ..movement("Pendiente de confirmar", "No se puede abrir", "−18,50 €")
            },
        ],
    ),
    (
        "20 de diciembre",
        &[movement("Extra de Navidad", "Ingreso", "+150,00 €")],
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
        Self::at(ix).is_some_and(|movement| movement.is_disabled)
    }

    fn item_accessibility_label(&self, ix: IndexPath, _: &App) -> Option<SharedString> {
        Self::at(ix).map(
            |Movement {
                 title,
                 detail,
                 amount,
                 ..
             }| format!("{title}, {detail}, {amount}").into(),
        )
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
        _: &mut Context<ListState<Self>>,
    ) -> Option<Row> {
        let Movement {
            title,
            detail,
            amount,
            is_disabled,
        } = Self::at(ix)?;
        Some(Row::new(title, title, detail, amount).disabled(is_disabled))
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
