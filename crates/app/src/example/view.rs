//! Asks for a concept, saves it and shows what is saved.

use gpui_kit::{
    AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, Role, StatefulInteractiveElement as _, Styled as _, Subscription, Task,
    TestSupportExt as _, Window,
    component::{
        ActiveTheme as _, TitleBar, h_flex,
        input::{InputEvent, InputState},
        label::Label,
        scroll::ScrollableElement as _,
        v_flex,
    },
    div,
};
use ui::{Field, TextStyles as _, button, card, card_title, empty, loading};

use super::model::{Expense, ExpenseError};
use crate::state::{AppState, SaveEvent};

pub struct ExampleView {
    state: Entity<AppState>,
    concept: Entity<InputState>,
    /// `None` until the first read ends.
    expenses: Option<Vec<Expense>>,
    error: Option<&'static str>,
    /// Replacing it drops the previous read, so a late answer never overwrites a newer one.
    _reading: Task<()>,
    _subscriptions: [Subscription; 3],
}

impl ExampleView {
    pub fn new(state: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let concept = cx.new(|cx| InputState::new(window, cx).placeholder("Cena"));
        concept.update(cx, |concept, cx| concept.focus(window, cx));
        let subscriptions = [
            cx.observe(&state, |_, _, cx| cx.notify()),
            cx.subscribe(&state, |this, _, event, cx| this.on_save_event(event, cx)),
            cx.subscribe(&concept, |this, _, event, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.save(cx);
                }
            }),
        ];
        let mut this = Self {
            state,
            concept,
            expenses: None,
            error: None,
            _reading: Task::ready(()),
            _subscriptions: subscriptions,
        };
        this.read_expenses(cx);
        this
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        self.error = None;
        let concept = self.concept.read(cx).value();
        self.state.update(cx, |state, cx| state.save(concept, cx));
    }

    fn on_save_event(&mut self, event: &SaveEvent, cx: &mut Context<Self>) {
        match event {
            SaveEvent::Saved => self.read_expenses(cx),
            SaveEvent::Failed(error) => self.error = Some(error_message(error)),
        }
        cx.notify();
    }

    fn read_expenses(&mut self, cx: &mut Context<Self>) {
        let read = self.state.read(cx).expenses(cx);
        self._reading = cx.spawn(async move |this, cx| {
            let expenses = read.await;
            // It fails only when the screen is gone, and then nobody needs the answer.
            let _ = this.update(cx, |this, cx| {
                this.expenses = Some(expenses);
                cx.notify();
            });
        });
    }

    fn render_form(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let saving = self.state.read(cx).is_saving();
        let status = if saving {
            "Guardando el gasto…"
        } else {
            "Listo"
        };
        v_flex()
            .gap_4()
            .child(Field::text("concept", "Concepto", &self.concept).error(self.error))
            .child(
                h_flex()
                    .gap_3()
                    .child(
                        button::primary("save", "Guardar gasto")
                            .loading(saving)
                            .on_click(cx.listener(|this, _, _, cx| this.save(cx))),
                    )
                    .child(
                        div()
                            .id("save-status")
                            .role(Role::Status)
                            .test_support()
                            .aria_label(status)
                            .text_note()
                            .text_color(cx.theme().muted_foreground)
                            .child(status),
                    ),
            )
    }

    fn render_expenses(&self) -> impl IntoElement {
        let list = card("expenses").child(card_title("Gastos guardados"));
        match self.expenses.as_deref() {
            None => list.child(loading("expenses-loading", "Cargando los gastos…")),
            Some([]) => list.child(div().id("expenses-empty").test_support().child(empty(
                "Todavía no hay gastos",
                "Escribe un concepto y guárdalo.",
            ))),
            // Expenses are only ever added at the end, so the position identifies them.
            Some(expenses) => {
                list.children(expenses.iter().enumerate().map(|(ix, expense)| {
                    Label::new(expense.concept().to_owned()).id(("expense", ix))
                }))
            }
        }
    }
}

impl Render for ExampleView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .text_body()
            .child(TitleBar::new())
            .child(
                div().flex_1().min_h_0().overflow_y_scrollbar().child(
                    v_flex()
                        .w_full()
                        .max_w_128()
                        .p_8()
                        .gap_6()
                        .child(Label::new("Apuntar un gasto").id("title").text_title())
                        .child(self.render_form(cx))
                        .child(self.render_expenses()),
                ),
            )
    }
}

/// Says what is wrong and what to do about it.
fn error_message(error: &ExpenseError) -> &'static str {
    match error {
        ExpenseError::EmptyConcept => "Escribe un concepto, por ejemplo «Cena».",
    }
}
