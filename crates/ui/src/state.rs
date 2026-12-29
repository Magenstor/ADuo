//! What a screen shows when it has nothing to show, or not yet.

use gpui_kit::{
    ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _,
    component::{
        empty::{Empty, EmptyDescription, EmptyHeader, EmptyTitle},
        skeleton::Skeleton,
        v_flex,
    },
    div,
};

use crate::{
    TextStyles as _,
    tokens::{color, radius},
};

/// Says that there is nothing yet and what to do. Add the button that does it with `content`.
pub fn empty(title: impl Into<SharedString>, description: impl Into<SharedString>) -> Empty {
    Empty::new().header(
        EmptyHeader::new()
            .title(EmptyTitle::new().text_section().child(title.into()))
            .description(
                EmptyDescription::new()
                    .text_body()
                    .child(description.into()),
            ),
    )
}

/// Holds the place of rows that are being read. `label` says what is loading.
pub fn loading(id: impl Into<ElementId>, label: impl Into<SharedString>) -> impl IntoElement {
    let label = label.into();
    let row = || Skeleton::new().h_9().rounded(radius::CONTROL);
    v_flex()
        .id(id)
        .test_support()
        .role(Role::Status)
        .aria_label(label.clone())
        .w_full()
        .gap_3()
        .child(div().text_body().text_color(color::MUTED).child(label))
        .children([row(), row(), row()])
}
