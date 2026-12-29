//! Writes the app's own events, one line each.
//!
//! An event carries fixed text and safe fields, such as a duration or an error kind. Never an
//! amount, a concept, a name or a key.

use std::{
    fmt::Debug,
    io::{self, Write},
    sync::{Mutex, PoisonError},
};

use tracing::{
    Event, Level, Metadata, Subscriber,
    field::{Field, Visit},
    span::{Attributes, Id, Record},
};

/// Crates whose events pass. We cannot vouch for what a library puts in its own.
const OWN_CRATES: [&str; 1] = ["app"];

pub struct Log<W>(Mutex<W>);

impl<W> Log<W> {
    pub fn new(writer: W) -> Self {
        Self(Mutex::new(writer))
    }
}

/// Sends the app's events to the standard error output.
pub fn install() {
    // It only fails if there is a log already, and `main` calls this once.
    let _ = tracing::subscriber::set_global_default(Log::new(io::stderr()));
}

impl<W: Write + Send + 'static> Subscriber for Log<W> {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        let origin = metadata.target().split("::").next().unwrap_or_default();
        metadata.is_event() && *metadata.level() <= Level::INFO && OWN_CRATES.contains(&origin)
    }

    fn event(&self, event: &Event<'_>) {
        let metadata = event.metadata();
        let mut line = Line(format!("{} {}", metadata.level(), metadata.target()));
        event.record(&mut line);
        line.0.push('\n');
        let mut writer = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        // If the log itself cannot be written, there is nowhere left to say so.
        let _ = writer.write_all(line.0.as_bytes());
    }

    // Spans are never enabled, so these do nothing.
    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }
    fn record(&self, _: &Id, _: &Record<'_>) {}
    fn record_follows_from(&self, _: &Id, _: &Id) {}
    fn enter(&self, _: &Id) {}
    fn exit(&self, _: &Id) {}
}

struct Line(String);

impl Visit for Line {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.0 += &match field.name() {
            "message" => format!(" {value:?}"),
            name => format!(" {name}={value:?}"),
        };
    }
}
