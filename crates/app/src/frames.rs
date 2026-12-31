//! Measures how evenly a long list scrolls under the glass. Development only.

use std::time::{Duration, Instant};

use gpui_kit::{
    App, Context, InteractiveElement as _, IntoElement, KeyBinding, ParentElement as _, Render,
    ScrollHandle, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    WindowOptions, actions, component::v_flex, div, point, px,
};

const FRAMES: usize = 600;
const ROWS: usize = 200;
const STEP: f32 = 12.;

actions!(frames, [MeasureFrames]);

pub fn init(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("cmd-shift-m", MeasureFrames, Some("Shell"))]);
}

/// The driver keeps the app in the background, where gpui paints at 30 frames per second.
pub fn at_full_speed(options: WindowOptions) -> WindowOptions {
    WindowOptions {
        inactive_frame_interval: None,
        ..options
    }
}

pub struct LongList {
    scroll: ScrollHandle,
    painted: Vec<Instant>,
}

impl LongList {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::measure_next_frame(window, cx);
        Self {
            scroll: ScrollHandle::new(),
            painted: Vec::with_capacity(FRAMES + 1),
        }
    }

    fn measure_next_frame(window: &mut Window, cx: &mut Context<Self>) {
        cx.on_next_frame(window, |this, window, cx| {
            this.painted.push(Instant::now());
            if this.painted.len() > FRAMES {
                this.log_gaps();
                return;
            }
            let offset = this.scroll.offset();
            this.scroll.set_offset(offset - point(px(0.), px(STEP)));
            cx.notify();
            Self::measure_next_frame(window, cx);
        });
    }

    fn log_gaps(&self) {
        let mut gaps: Vec<_> = self
            .painted
            .windows(2)
            .map(|pair| pair[1] - pair[0])
            .collect();
        gaps.sort();
        let ms = |percent: usize| {
            let gap = gaps.get(gaps.len() * percent / 100).or(gaps.last());
            gap.map(Duration::as_secs_f64).unwrap_or_default() * 1000.
        };
        tracing::info!(
            p50_ms = ms(50),
            p95_ms = ms(95),
            p99_ms = ms(99),
            max_ms = ms(100),
            "frames measured"
        );
    }
}

impl Render for LongList {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let rows = (0..ROWS).map(|row| {
            let wide_text = format!("Gasto inventado {row}, −12,50 €. ").repeat(8);
            div().h_11().flex_none().truncate().child(wide_text)
        });
        v_flex()
            .id("long-list")
            .test_support()
            .size_full()
            .px_8()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(rows)
    }
}
