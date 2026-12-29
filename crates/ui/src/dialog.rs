//! A dialog with a short form. gpui-kit keeps the focus inside, closes it with `Esc` and gives the
//! focus back.

use std::rc::Rc;

use gpui_kit::{
    AnyView, App, IntoElement, ParentElement as _, SharedString, Styled as _, Window,
    component::{WindowExt as _, dialog::DialogFooter},
    div, px,
};

use crate::{Field, TextStyles as _, button, tokens::color};

/// Opens `form` on the glass, with a button that submits it and another that cancels.
///
/// `submit` runs from the button and from `Enter`. It answers whether the dialog can close, so a
/// form with a mistake stays open.
pub fn open(
    title: impl Into<SharedString>,
    submit_label: impl Into<SharedString>,
    form: impl Into<AnyView>,
    submit: impl Fn(&mut Window, &mut App) -> bool + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let (title, submit_label, form) = (title.into(), submit_label.into(), form.into());
    let submit = Rc::new(submit);
    window.open_dialog(cx, move |dialog, _, _| {
        let on_enter = submit.clone();
        let on_click = submit.clone();
        dialog
            .w(px(560.))
            .centered()
            .close_button(false)
            .p_7()
            .bg(color::GLASS)
            .border_color(color::GLASS_BORDER)
            .title(div().text_section().child(title.clone()))
            .child(form.clone())
            .on_ok(move |_, window, cx| on_enter(window, cx))
            .footer(
                DialogFooter::new()
                    .justify_start()
                    .child(
                        button::primary("dialog-submit", submit_label.clone()).on_click(
                            move |_, window, cx| {
                                if on_click(window, cx) {
                                    window.close_dialog(cx);
                                }
                            },
                        ),
                    )
                    .child(
                        button::outline("dialog-cancel", "Cancelar")
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    ),
            )
    });
}

/// Lays out the fields of a dialog in two columns.
pub fn fields(fields: impl IntoIterator<Item = Field>) -> impl IntoElement {
    div()
        .grid()
        .grid_cols(2)
        .gap_x_3p5()
        .gap_y_3()
        .pt_2()
        .children(fields.into_iter().map(Field::on_glass))
}
