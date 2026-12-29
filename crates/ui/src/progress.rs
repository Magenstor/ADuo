use gpui_kit::{
    App, ElementId, Hsla, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _,
    Window,
    base::{self, ProgressIndicator, ProgressTrack},
    relative,
};

use crate::tokens::{color, radius};

/// A straight bar with how much of something is done or spent.
///
/// Built on the unstyled bar of gpui-kit: the styled one tints the track with the color of the bar,
/// and the approved track is gray.
#[derive(IntoElement)]
pub struct Progress {
    id: ElementId,
    label: SharedString,
    percent: f32,
    color: Hsla,
}

impl Progress {
    /// `percent` goes from 0 to 100. The bar stays full above it.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        percent: f32,
        color: impl Into<Hsla>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            percent: if percent.is_finite() {
                percent.clamp(0., 100.)
            } else {
                0.
            },
            color: color.into(),
        }
    }
}

impl RenderOnce for Progress {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        base::Progress::new(self.id)
            .value(self.percent)
            .accessibility_label(self.label)
            .w_full()
            .h_3p5()
            .child(
                ProgressTrack::new()
                    .size_full()
                    .rounded(radius::BAR)
                    .bg(color::FILL)
                    .child(
                        ProgressIndicator::new()
                            .h_full()
                            .w(relative(self.percent / 100.))
                            .rounded(radius::BAR)
                            .bg(self.color),
                    ),
            )
    }
}
