//! The start whose window takes the files of later starts.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use diacraft_ui_egui::DocumentOpens;

use super::endpoint::Endpoint;
use super::listener::Listener;
use super::lock::Lock;
use super::service::Service;
use super::stream::Stream;
use super::{Place, Timing, token};

/// How long the end waits for the listener to hear of it.
const WAKE: Duration = Duration::from_millis(250);

/// The start whose window takes the files: it holds the lock and listens until [`Running::end`], or until it is dropped.
pub struct Running {
    /// `None` once it has ended.
    lock: Option<Lock>,
    endpoint: Endpoint,
    folder: PathBuf,
    closed: Arc<AtomicBool>,
}

impl Running {
    /// Listens, and says where in the settings folder. `lock` is taken.
    pub(super) fn begin(lock: Lock, place: &Place, opens: &DocumentOpens, timing: Timing) -> Result<Running, String> {
        // What a window that crashed left there, so that no start sends its path to whoever listens at that port now.
        Endpoint::clear(&place.folder);
        let token = token::fresh()?;
        let (listener, at) = Listener::bind(&place.transport)?;
        let closed = Arc::new(AtomicBool::new(false));
        let endpoint = Endpoint { at, token, screen: place.screen.clone() };
        let service = Service { token: endpoint.token.clone(), opens: opens.clone(), timing, closed: Arc::clone(&closed) };
        // From here on, an error drops `running`, which takes away what was made.
        let running = Running { lock: Some(lock), endpoint, folder: place.folder.clone(), closed };
        running.endpoint.write(&place.folder)?;
        std::thread::Builder::new()
            .name("diacraft-listen".into())
            .spawn(move || service.run(&listener))
            .map_err(|e| format!("the listener got no thread: {e}"))?;
        Ok(running)
    }

    /// Closes the listener and lets go of the lock: the next start opens a window of its own and takes this one's place. Only the first call does anything.
    pub fn end(&mut self) {
        let Some(lock) = self.lock.take() else { return };
        self.closed.store(true, Ordering::Release);
        // The listener waits for a connection: this one tells it to look. One that is gone already needs no telling.
        drop(Stream::connect(&self.endpoint.at, WAKE));
        // While the lock is held, so that it is never the next window's.
        Endpoint::clear(&self.folder);
        lock.release();
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.end();
    }
}
