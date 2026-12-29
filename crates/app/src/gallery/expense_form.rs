use gpui_kit::{
    App, AppContext as _, Context, Entity, IntoElement, Render, Subscription, Window,
    component::{
        IndexPath,
        input::{InputEvent, InputState},
        select::SelectState,
    },
};
use money::Money;
use ui::{Field, dialog};

/// The dialog of `docs/diseno/dialogo-gasto.png`. It checks the form and saves nothing.
pub struct ExpenseForm {
    amount: Entity<InputState>,
    concept: Entity<InputState>,
    category: Entity<SelectState<Vec<&'static str>>>,
    pot: Entity<SelectState<Vec<&'static str>>>,
    amount_error: Option<&'static str>,
    concept_error: Option<&'static str>,
    _subscriptions: [Subscription; 2],
}

impl ExpenseForm {
    pub fn open(window: &mut Window, cx: &mut App) {
        let form = cx.new(|cx| Self::new(window, cx));
        let submitted = form.clone();
        dialog::open(
            "Nuevo gasto",
            "Guardar gasto",
            form.clone(),
            move |window, cx| submitted.update(cx, |form, cx| form.submit(window, cx)),
            window,
            cx,
        );
        form.update(cx, |form, cx| {
            form.amount
                .update(cx, |amount, cx| amount.focus(window, cx));
        });
    }

    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut text = |placeholder: &'static str| {
            cx.new(|cx| InputState::new(window, cx).placeholder(placeholder))
        };
        let amount = text("12,50 o 8+4,50");
        let concept = text("Supermercado");
        let mut select = |options: Vec<&'static str>| {
            cx.new(|cx| SelectState::new(options, Some(IndexPath::new(0)), window, cx))
        };
        let category = select(vec!["Comida", "Ocio", "Transporte", "Hogar"]);
        let pot = select(vec!["Día a día", "Ahorro", "Casa"]);
        let subscriptions = [
            cx.subscribe(&amount, |form, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    form.amount_error = None;
                    cx.notify();
                }
            }),
            cx.subscribe(&concept, |form, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    form.concept_error = None;
                    cx.notify();
                }
            }),
        ];
        Self {
            amount,
            concept,
            category,
            pot,
            amount_error: None,
            concept_error: None,
            _subscriptions: subscriptions,
        }
    }

    /// Leaves the focus on the first mistake.
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let amount = self.amount.read(cx).value().parse::<Money>();
        let is_positive = amount.is_ok_and(|amount| amount > Money::default());
        self.amount_error =
            (!is_positive).then_some("Escribe un importe mayor que cero, por ejemplo 12,50.");
        self.concept_error = (self.concept.read(cx).value().trim().is_empty())
            .then_some("Escribe un concepto, por ejemplo «Cena».");
        cx.notify();

        let first_mistake = if self.amount_error.is_some() {
            &self.amount
        } else if self.concept_error.is_some() {
            &self.concept
        } else {
            return true;
        };
        first_mistake.update(cx, |field, cx| field.focus(window, cx));
        false
    }
}

impl Render for ExpenseForm {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        dialog::fields([
            Field::text("amount", "Importe", &self.amount).error(self.amount_error),
            Field::text("expense-concept", "Concepto", &self.concept).error(self.concept_error),
            Field::select("category", "Categoría", &self.category),
            Field::select("pot", "Bolsa", &self.pot),
        ])
    }
}
