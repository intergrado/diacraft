//! Whether the person wants less movement on the screen, as the system keeps it: the window asks before it lets anything glide (`DiacraftApp::with_less_movement`).
//!
//! macOS tells it by its workspace ("Reduce motion"), Windows by the person's registry ("Animation effects") and Linux by the desktop portal ([`portal`]). Nothing is asked of another
//! system, which counts as no wish.

#[cfg(any(target_os = "linux", test))]
mod portal;
#[cfg(any(windows, test))]
mod preferences_mask;

/// What the window asks before something glides: `None` while the system has not answered. It is called each time. A choice changed while the program runs counts from the next glide on in
/// macOS and Windows, and from the next start in Linux, whose portal is asked once, here.
pub fn asker() -> impl Fn() -> Option<bool> + Send + Sync + 'static {
    #[cfg(target_os = "linux")]
    let asked = portal::Asked::with(portal::wants_less);
    move || {
        #[cfg(target_os = "linux")]
        return asked.wish();
        #[cfg(target_os = "macos")]
        return Some(objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion());
        #[cfg(windows)]
        return Some(preferences_mask::wants_less());
        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        Some(false)
    }
}
