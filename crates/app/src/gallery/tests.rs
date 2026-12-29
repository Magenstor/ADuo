use gpui_kit::{
    AppContext as _, TestAppContext, component::WindowExt as _, test::TestWindowExt as _,
};

use super::Gallery;

#[gpui_kit::test]
async fn the_expense_form_accepts_only_an_amount_above_zero(cx: &mut TestAppContext) {
    let opening = cx.update(|cx| {
        gpui_kit::init(cx);
        ui::theme::apply(cx);
        let options = super::window_options(cx);
        gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| Gallery::new(window, cx))
        })
    });
    let (window, _) = opening.await.unwrap();
    let mut update = |act: &dyn Fn(&mut gpui_kit::Window, &mut gpui_kit::App)| {
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            act(window, cx);
        })
        .unwrap();
        cx.run_until_parked();
    };
    update(&|window, cx| window.click("new-expense", cx));
    update(&|window, cx| {
        window.click("expense-concept", cx);
        window.input("Cena", cx);
    });
    for (amount, closes) in [("", false), ("0", false), ("-5", false), ("8+4,50", true)] {
        update(&|window, cx| {
            window.click("amount", cx);
            window.press("cmd-a", cx);
            window.press("backspace", cx);
            window.input(amount, cx);
            window.press("enter", cx);
        });
        update(&|window, cx| assert_eq!(!window.has_active_dialog(cx), closes, "{amount:?}"));
    }
}
