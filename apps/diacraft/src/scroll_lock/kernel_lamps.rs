//! The lamps of Scroll Lock as the Linux kernel shows them, for a window on Wayland, which is told nothing of the lock. A desktop that keeps a Scroll Lock lights them.

use std::fs::{self, File};
use std::io::Read as _;
use std::path::Path;

/// Where the kernel shows the lamps of the machine, a folder for each. Everybody may read them.
pub const FOLDER: &str = "/sys/class/leds";

/// How the folder of a keyboard's Scroll Lock lamp ends: `input3::scrolllock`.
const LAMP: &str = "::scrolllock";

/// The most lamps of the machine that are looked at.
const MOST_LAMPS: usize = 4096;

/// The most bytes read of a lamp's brightness, a short whole number.
const MOST_BYTES: u64 = 16;

/// Whether one of the Scroll Lock lamps in `folder` is lit. `None` when there is none that can be read.
pub fn any_lit(folder: &Path) -> Option<bool> {
    let mut known = None;
    for lamp in fs::read_dir(folder).ok()?.take(MOST_LAMPS).flatten() {
        if !lamp.file_name().to_str().is_some_and(|name| name.ends_with(LAMP)) {
            continue;
        }
        match is_lit(&lamp.path().join("brightness")) {
            Some(true) => return Some(true),
            Some(false) => known = Some(false),
            // A keyboard that was just unplugged: another one may tell.
            None => {}
        }
    }
    known
}

/// Whether the lamp whose brightness the file at `path` gives is lit: any brightness but 0.
fn is_lit(path: &Path) -> Option<bool> {
    let mut text = String::new();
    File::open(path).ok()?.take(MOST_BYTES).read_to_string(&mut text).ok()?;
    text.trim().parse::<u32>().ok().map(|brightness| brightness > 0)
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft/src/scroll_lock/kernel_lamps/tests.rs"]
mod tests;
