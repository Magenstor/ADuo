use gpui_kit::{
    ElementId, IntoElement, ParentElement as _, SharedString, StyleRefinement, Styled as _,
    component::group_box::{GroupBox, GroupBoxVariants as _},
    div,
};

use crate::{TextStyles as _, tokens::radius};

/// The solid surface that holds data.
pub fn card(id: impl Into<ElementId>) -> GroupBox {
    GroupBox::new()
        .id(id)
        .fill()
        .content_style(StyleRefinement::default().rounded(radius::CARD).p_6())
}

pub fn card_title(title: impl Into<SharedString>) -> impl IntoElement {
    div().text_section().child(title.into())
}
