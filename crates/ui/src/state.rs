use gpui_kit::{
    ElementId, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _,
    component::{
        empty::{Empty, EmptyDescription, EmptyHeader, EmptyTitle},
        live_region::LiveRegion,
        skeleton::Skeleton,
        v_flex,
    },
};

use crate::{
    TextStyles as _,
    tokens::{color, radius},
};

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

pub fn loading(id: impl Into<ElementId>, label: impl Into<SharedString>) -> impl IntoElement {
    let label = label.into();
    let row = || Skeleton::new().h_9().rounded(radius::CONTROL);
    v_flex()
        .id(id)
        .test_support()
        .aria_label(label.clone())
        .w_full()
        .gap_3()
        .child(
            LiveRegion::new("message", label)
                .text_body()
                .text_color(color::MUTED),
        )
        .children([row(), row(), row()])
}
