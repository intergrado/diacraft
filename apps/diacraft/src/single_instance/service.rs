//! Answers the starts that hand their files over, on threads of its own.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use diacraft_engine::guard;
use diacraft_ui_egui::DocumentOpens;

use super::listener::Listener;
use super::request::{self, Request};
use super::stream::Stream;
use super::{TAKEN, Timing};

/// The connections served at once. One more is closed, and its start tries again.
const MOST_CONNECTIONS: usize = 16;

/// How long the listener rests when it cannot take a connection (no more file descriptors, say).
const REST: Duration = Duration::from_millis(100);

/// What a connection needs to know: the token, the window's queue and the waits.
pub(super) struct Service {
    pub(super) token: String,
    pub(super) opens: DocumentOpens,
    pub(super) timing: Timing,
    /// The window ends: the next connection is the last.
    pub(super) closed: Arc<AtomicBool>,
}

impl Service {
    /// Takes every connection of `listener` until the window ends. Each has a thread of its own, so one that connects and says nothing holds up no other.
    pub(super) fn run(self, listener: &Listener) {
        // Each connection's thread holds one: the count of them is the count of the connections, and this one.
        let service = Arc::new(self);
        loop {
            let accepted = listener.accept();
            if service.closed.load(Ordering::Acquire) {
                return;
            }
            let Ok(stream) = accepted else {
                std::thread::sleep(REST);
                continue;
            };
            if Arc::strong_count(&service) > MOST_CONNECTIONS {
                continue;
            }
            let mine = Arc::clone(&service);
            let spawned = std::thread::Builder::new().name("diacraft-hand-over".into()).spawn(move || {
                // A panic ends this connection alone, and its start opens a window of its own.
                if guard::catch_panic(|| mine.answer(&stream)).is_err() {
                    log::error!("a hand-over ended with a panic");
                }
            });
            if let Err(e) = spawned {
                log::warn!("a hand-over got no thread: {e}");
            }
        }
    }

    /// Reads one request, gives its files to the window and says so once a frame has taken them. Whatever else happens is not answered.
    fn answer(&self, stream: &Stream) {
        let Some(until) = Instant::now().checked_add(self.timing.request) else { return };
        let asked = stream.read_line(until, request::MOST_BYTES).and_then(|line| Request::read(&line, &self.token));
        let Some(Request { files, wait }) = asked else {
            log::debug!("a connection that is none of DiaCraft's starts was closed");
            return;
        };
        if !self.opens.hand_over(files, wait.min(self.timing.frame)) {
            return;
        }
        if let Some(until) = Instant::now().checked_add(self.timing.request) {
            // A start that is gone by now opened the file itself: it is open twice, and not lost.
            let _ = stream.write_line(TAKEN, until);
        }
    }
}
