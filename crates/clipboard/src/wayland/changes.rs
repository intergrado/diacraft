//! The count of the changes of the selection, which the compositor tells of: each change makes a new offer, also one of the same names.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Instant;

use super::Compositor;

/// The changes a thread of its own counts, while the compositor tells of them.
pub(super) struct Changes {
    count: Arc<AtomicU64>,
    watching: Arc<AtomicBool>,
    stop: Stop,
}

/// A watch of the selection. The first [`Watching::next`] is the selection as it is, each one after it a change.
pub(super) trait Watching {
    fn stopper(&self) -> Stop;
    /// Waits for the selection; `false` once stopped, or when the connection ends.
    fn next(&mut self) -> bool;
}

/// What ends a [`Watching::next`] that waits, from any thread.
pub(super) type Stop = Box<dyn Fn() + Send>;

impl Changes {
    /// Starts watching `compositor`; `None` when it cannot be watched, or does not say what its selection is by `deadline`.
    pub(super) fn watch(compositor: Arc<dyn Compositor>, deadline: Instant) -> Option<Changes> {
        let (count, watching) = (Arc::new(AtomicU64::new(0)), Arc::new(AtomicBool::new(false)));
        let (counted, alive) = (Arc::clone(&count), Arc::clone(&watching));
        // Nothing is buffered: a thread whose program gave up waiting ends.
        let (ready, readied) = mpsc::sync_channel(0);
        std::thread::Builder::new()
            .name("diacraft-clipboard-wayland-watch".to_owned())
            .spawn(move || run(compositor.as_ref(), &ready, &alive, &counted))
            .map_err(|why| log::debug!("no thread to watch the clipboard: {why}"))
            .ok()?;
        let stop = readied.recv_timeout(deadline.saturating_duration_since(Instant::now())).ok()?;
        Some(Changes { count, watching, stop })
    }

    /// The count of the changes until now, `None` once the watch has ended.
    pub(super) fn count(&self) -> Option<u64> {
        self.watching.load(Ordering::SeqCst).then(|| self.count.load(Ordering::SeqCst))
    }
}

impl Drop for Changes {
    fn drop(&mut self) {
        (self.stop)();
    }
}

/// The watch: says it is ready once the selection has been told, then counts each change until it ends.
fn run(compositor: &dyn Compositor, ready: &mpsc::SyncSender<Stop>, watching: &AtomicBool, count: &AtomicU64) {
    let Some(mut watch) = compositor.watch() else { return };
    if !watch.next() {
        return;
    }
    watching.store(true, Ordering::SeqCst);
    if ready.send(watch.stopper()).is_err() {
        return;
    }
    while watch.next() {
        count.fetch_add(1, Ordering::SeqCst);
    }
    watching.store(false, Ordering::SeqCst);
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/clipboard/src/wayland/changes/tests.rs"]
mod tests;
