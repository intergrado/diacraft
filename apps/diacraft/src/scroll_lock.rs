//! Whether Scroll Lock is on, as this machine's system tells it: the window's host for it ([`ScrollLock`]).
//!
//! Windows gives the state of the key itself. An X server gives the keyboard's lamp of that name, over a connection of our own. A window on Wayland is told of no lock, so there the
//! kernel's word on that lamp counts. Both lamps are read on a thread of their own, as an answer may take long. A Mac has no such key.

#[cfg(all(unix, not(target_os = "macos")))]
pub mod apart;

#[cfg(all(unix, not(target_os = "macos")))]
mod kernel_lamps;
#[cfg(all(unix, not(target_os = "macos")))]
mod lamp;
#[cfg(windows)]
mod toggle;

use diacraft_ui_egui::ScrollLock;

/// The longest the window waits for the state of the lamp, for one press of a key that scrolls: as long as it waits for the clipboard.
#[cfg(all(unix, not(target_os = "macos")))]
const ANSWER_WITHIN: std::time::Duration = std::time::Duration::from_millis(100);

/// This machine's Scroll Lock, for `DiacraftApp::with_scroll_lock`. `None` where there is no such key, or no way to ask for it.
#[cfg(windows)]
pub fn system() -> Option<Box<dyn ScrollLock>> {
    Some(Box::new(toggle::Toggle))
}

/// This machine's Scroll Lock, for `DiacraftApp::with_scroll_lock`. `None` where there is no such key, or no way to ask for it.
#[cfg(all(unix, not(target_os = "macos")))]
pub fn system() -> Option<Box<dyn ScrollLock>> {
    use diacraft_clipboard::system::{Choice, choose};

    // The window system the window uses, by winit's own order. A window on Wayland does not ask the X server beside it, which hears of the keys only while a window of its own has them.
    let lamp = match choose(|name| std::env::var_os(name)) {
        Choice::X11 => apart::Apart::new(ANSWER_WITHIN, || {
            let lamp = lamp::Lamp::open()?;
            Some(move || lamp.is_lit())
        }),
        Choice::Wayland => apart::Apart::new(ANSWER_WITHIN, || Some(|| kernel_lamps::any_lit(std::path::Path::new(kernel_lamps::FOLDER)))),
        Choice::Nothing => None,
    }?;
    Some(Box::new(lamp))
}

/// This machine's Scroll Lock, for `DiacraftApp::with_scroll_lock`. `None` where there is no such key, or no way to ask for it.
#[cfg(not(any(windows, all(unix, not(target_os = "macos")))))]
pub fn system() -> Option<Box<dyn ScrollLock>> {
    None
}
