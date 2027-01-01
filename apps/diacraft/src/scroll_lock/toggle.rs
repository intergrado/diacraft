//! Scroll Lock on Windows: the key's own on and off, which the system keeps with the keys of the thread that has the window.

use diacraft_ui_egui::ScrollLock;
use winsafe::co::VK;

/// The Scroll Lock key of Windows.
pub struct Toggle;

impl ScrollLock for Toggle {
    fn is_on(&mut self) -> Option<bool> {
        // Two answers: whether the key is held down, and whether it is on.
        let (_, on) = winsafe::GetKeyState(VK::SCROLL);
        Some(on)
    }
}
