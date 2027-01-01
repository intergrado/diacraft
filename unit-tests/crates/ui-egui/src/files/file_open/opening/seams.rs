//! A disk that answers when a test lets it, behind the `test-support` feature.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use super::{Failure, Opened, read_in_new_session};
use crate::app::DiacraftApp;

static HELD: AtomicBool = AtomicBool::new(false);

impl DiacraftApp {
    /// Holds each file that is opened from now on before it is read, until [`DiacraftApp::let_readings_go`]. For tests.
    pub fn hold_readings(&mut self) {
        HELD.store(true, Ordering::SeqCst);
        self.opening.reader = when_let_go;
    }

    /// Lets the files that are held be read. For tests.
    pub fn let_readings_go(&mut self) {
        HELD.store(false, Ordering::SeqCst);
    }
}

/// The window's own reader, once the test lets it go, and at the latest after thirty seconds, so that a failing test ends.
fn when_let_go(path: &Path, edit_template: bool) -> Result<Opened, Failure> {
    for _ in 0..3000 {
        if !HELD.load(Ordering::SeqCst) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    read_in_new_session(path, edit_template)
}
