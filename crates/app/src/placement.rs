//! Remembers the size and the position of the window.
//!
//! In a plain file, because they are needed before the database is open.

use std::{
    env, fmt, fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

use gpui_kit::{
    App, AppContext as _, Bounds, Context, Pixels, Size, Window, WindowBounds, WindowOptions,
    point, px, size,
};

const FILE: &str = "Library/Application Support/ADuo/window";
const SETTLED: Duration = Duration::from_millis(300);

#[derive(Clone, PartialEq, Debug)]
pub struct Placement {
    display: String,
    /// Relative to the display, as gpui gives them.
    bounds: Bounds<Pixels>,
}

pub fn file() -> Option<PathBuf> {
    Some(env::home_dir()?.join(FILE))
}

pub fn read(file: &Path) -> Option<Placement> {
    Placement::parse(&fs::read_to_string(file).ok()?)
}

pub fn remember<T: 'static>(file: PathBuf, window: &mut Window, cx: &mut Context<T>) {
    let mut writing = None;
    cx.observe_window_bounds(window, move |_, window, cx| {
        let file = file.clone();
        let next = cx.spawn_in(window, async move |_, cx| {
            cx.background_executor().timer(SETTLED).await;
            let Ok(Some(placement)) = cx.update(|window, cx| Placement::of(window, cx)) else {
                return;
            };
            let write = cx.background_spawn(async move { write(&file, &placement) });
            if write.await.is_err() {
                tracing::warn!("the window position was not saved");
            }
        });
        // Dropping the earlier task cancels it, so only the last of a series of changes is written.
        drop(writing.replace(next));
    })
    .detach();
}

fn write(file: &Path, placement: &Placement) -> io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let whole = file.with_extension("new");
    fs::write(&whole, placement.to_string())?;
    fs::rename(whole, file)
}

impl Placement {
    fn of(window: &Window, cx: &App) -> Option<Self> {
        Some(Self {
            display: window.display(cx)?.uuid().ok()?.to_string(),
            bounds: window.window_bounds().get_bounds(),
        })
    }

    fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split_whitespace();
        let display = parts.next()?.to_owned();
        let numbers: Vec<f32> = parts.map(|part| part.parse().ok()).collect::<Option<_>>()?;
        let [x, y, width, height] = numbers[..] else {
            return None;
        };
        let makes_sense =
            numbers.iter().all(|number| number.is_finite()) && width > 0. && height > 0.;
        makes_sense.then(|| Self {
            display,
            bounds: Bounds::new(point(px(x), px(y)), size(px(width), px(height))),
        })
    }

    /// Changes nothing if the display is gone.
    pub fn restore(&self, options: WindowOptions, cx: &App) -> WindowOptions {
        let display = cx.displays().into_iter().find(|display| {
            display
                .uuid()
                .is_ok_and(|uuid| uuid.to_string() == self.display)
        });
        let Some(display) = display else {
            return options;
        };
        let smallest = options.window_min_size.unwrap_or_default();
        let bounds = fit(self.bounds, display.visible_bounds(), smallest);
        WindowOptions {
            display_id: Some(display.id()),
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..options
        }
    }
}

impl fmt::Display for Placement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Bounds { origin, size } = self.bounds;
        let numbers = [origin.x, origin.y, size.width, size.height].map(f32::from);
        let [x, y, width, height] = numbers;
        write!(f, "{} {x} {y} {width} {height}", self.display)
    }
}

fn fit(bounds: Bounds<Pixels>, area: Bounds<Pixels>, smallest: Size<Pixels>) -> Bounds<Pixels> {
    let size = bounds.size.min(&area.size).max(&smallest);
    let within = |start: Pixels, first: Pixels, last: Pixels| start.min(last).max(first);
    let origin = point(
        within(bounds.left(), area.left(), area.right() - size.width),
        within(bounds.top(), area.top(), area.bottom() - size.height),
    );
    Bounds::new(origin, size)
}

#[cfg(test)]
mod tests {
    use std::{io::Read as _, prelude::v1::test};

    use gpui_kit::{AnyWindowHandle, Empty, TestAppContext};

    use super::*;
    use crate::log::Log;

    const SMALLEST: Size<Pixels> = size(px(1000.), px(600.));

    fn bounds(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
    }

    #[test]
    fn what_is_written_reads_the_same() {
        let placement = Placement {
            display: "37d8832a-2d66-02ca-b9f7-8f30a301b230".into(),
            bounds: bounds(-12.5, 33.3, 1120., 740.),
        };
        assert_eq!(Placement::parse(&placement.to_string()), Some(placement));
    }

    #[test]
    fn a_broken_file_is_ignored() {
        for text in [
            "",
            "display",
            "display 1 2 1120",
            "display 1 2 1120 740 5",
            "display 1 2 1120 tall",
            "display NaN 2 1120 740",
            "display 1 2 inf 740",
            "display 1 2 -1120 740",
            "display 1 2 1120 0",
        ] {
            assert_eq!(Placement::parse(text), None, "{text}");
        }
    }

    #[test]
    fn the_window_fits_in_the_display() {
        let area = bounds(0., 25., 1440., 875.);
        for (saved, fitted) in [
            (
                bounds(100., 60., 1120., 740.),
                bounds(100., 60., 1120., 740.),
            ),
            (
                bounds(-300., -300., 1120., 740.),
                bounds(0., 25., 1120., 740.),
            ),
            (
                bounds(1400., 890., 1120., 740.),
                bounds(320., 160., 1120., 740.),
            ),
            (bounds(0., 25., 9e9, 9e9), area),
            (bounds(0., 25., 10., 10.), bounds(0., 25., 1000., 600.)),
        ] {
            assert_eq!(fit(saved, area, SMALLEST), fitted);
        }
        let tiny = bounds(0., 25., 800., 500.);
        let smallest = bounds(0., 25., 1000., 600.);
        assert_eq!(fit(bounds(50., 50., 900., 550.), tiny, SMALLEST), smallest);
    }

    async fn open(file: &Path, cx: &mut TestAppContext) -> AnyWindowHandle {
        let file = file.to_owned();
        let opening = cx.update(|cx| {
            gpui_kit::init(cx);
            gpui_kit::open_window(crate::window_options(cx), cx, move |window, cx| {
                cx.new(|cx| {
                    remember(file, window, cx);
                    Empty
                })
            })
        });
        opening.await.unwrap().0
    }

    fn resize_and_wait(cx: &mut TestAppContext, window: AnyWindowHandle, width: f32, millis: u64) {
        cx.simulate_window_resize(window, size(px(width), px(800.)));
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_millis(millis));
        cx.run_until_parked();
    }

    #[gpui_kit::test]
    async fn the_window_comes_back_where_it_was(cx: &mut TestAppContext) {
        let folder = env::temp_dir().join(format!("aduo-placement-{}", std::process::id()));
        let file = folder.join("ADuo/window");
        assert_eq!(read(&file), None);
        let window = open(&file, cx).await;

        resize_and_wait(cx, window, 1200., 200);
        resize_and_wait(cx, window, 1300., 299);
        assert_eq!(read(&file), None, "the window was still changing");
        cx.executor().advance_clock(Duration::from_millis(1));
        cx.run_until_parked();

        let saved = read(&file).unwrap();
        fs::remove_dir_all(folder).unwrap();
        cx.update(|cx| {
            let restored = saved.restore(crate::window_options(cx), cx);
            assert_eq!(restored.display_id, cx.primary_display().map(|d| d.id()));
            let size = restored.window_bounds.unwrap().get_bounds().size;
            assert_eq!(size, gpui_kit::size(px(1300.), px(800.)));

            let far_away = Placement {
                bounds: bounds(9000., 9000., 10., 10.),
                ..saved.clone()
            };
            let restored = far_away.restore(crate::window_options(cx), cx);
            let visible = bounds(920., 480., 1000., 600.);
            assert_eq!(restored.window_bounds.unwrap().get_bounds(), visible);

            let gone = Placement {
                display: "another display".into(),
                ..saved
            };
            let default = crate::window_options(cx);
            let centered = default.window_bounds;
            let restored = gone.restore(default, cx);
            assert_eq!(restored.window_bounds, centered);
            assert!(restored.display_id.is_none());
        });
    }

    #[gpui_kit::test]
    async fn a_failed_write_only_leaves_a_fixed_text_in_the_log(cx: &mut TestAppContext) {
        let (mut output, writer) = io::pipe().unwrap();
        // With a single subscriber, `tracing` lets a parallel test's thread switch our events off.
        let _second = tracing::Dispatch::new(Log::new(io::sink()));
        let logging = tracing::subscriber::set_default(Log::new(writer));
        let window = open(Path::new("/dev/null/window"), cx).await;
        resize_and_wait(cx, window, 1300., 300);

        drop(logging);
        let mut log = String::new();
        output.read_to_string(&mut log).unwrap();
        assert_eq!(
            log,
            "WARN app::placement the window position was not saved\n"
        );
    }
}
