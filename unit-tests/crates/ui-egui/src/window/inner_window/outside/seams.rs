//! What the tests of the windows outside the program's give and ask, behind the `test-support` feature: the screens of a pretended desktop, and how often they were looked at.

use egui::Rect;

use super::screens::Screens;
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Gives the window the screens of a pretended desktop, as the system lists them for a real one, in the desktop's unit.
    pub fn pretend_screens(&mut self, screens: &[Rect]) {
        self.take_screens(Screens::new(screens.iter().copied()));
    }

    /// Gives the window the kind of display handle of a pretended desktop.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn pretend_wayland(&mut self, wayland: bool) {
        self.take_wayland(wayland);
    }
}
