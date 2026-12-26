//! What opening exported files shows the tests, behind the `test-support` feature.

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether a program is being started for a file just written.
    pub fn opening_exported_file(&self) -> bool {
        self.exporting.opened.opening.is_some()
    }
}
