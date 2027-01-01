//! The desktop's opening of a picture or a PDF the window has just written (`diacraft_ui_egui`'s `open_exported`), with the system's program for its type.
//!
//! The path is one DiaCraft made and wrote, never text of a drawing. The program gets it as one argument of its own, with no shell between: `xdg-open` on Linux, `/usr/bin/open`
//! on a Mac, and on Windows the shell's `ShellExecute` with the verb `open`. Only a plain file at a full path whose type is in [`OPENED_TYPES`] is handed on, so that a file
//! whose program is a shell or a launcher (`.sh`, `.desktop`, `.exe`) never is.

use std::path::Path;
use std::sync::Arc;

use diacraft_ui_egui::{FileOpener, OpenError};

#[cfg(unix)]
use std::process::{Command, Stdio};

/// The types handed to the system's program: the pictures Export writes, compressed forms among them, and PDF.
const OPENED_TYPES: [&str; 17] =
    ["png", "jpg", "jpeg", "jpe", "jfif", "gif", "tif", "tiff", "bmp", "dib", "svg", "svgz", "emf", "emz", "wmf", "wmz", "pdf"];

/// The program that opens a file with the system's program for its type, on a Mac.
#[cfg(target_os = "macos")]
const PROGRAM: &str = "/usr/bin/open";

/// The program that opens a file with the system's program for its type, on Linux and the other desktops of Unix.
#[cfg(all(unix, not(target_os = "macos")))]
const PROGRAM: &str = "xdg-open";

/// The window's opener of a picture or a PDF it wrote: the system's program for the type. Refused in words: a path that is not absolute, a type that is not in
/// [`OPENED_TYPES`], and a file that is not there or is not a plain file (a link is not followed).
pub fn opener() -> FileOpener {
    opener_with(start_program)
}

/// An opener that makes the checks of [`opener`] and hands the path to `start` (a test gives its own).
pub fn opener_with(start: impl Fn(&Path) -> Result<(), String> + Send + Sync + 'static) -> FileOpener {
    Arc::new(move |path: &Path| {
        check(path).map_err(OpenError::Refused)?;
        start(path).map_err(OpenError::NotStarted)
    })
}

/// Why `path` is not handed to the system's program, or `Ok` when it may be.
fn check(path: &Path) -> Result<(), String> {
    let listed = path.extension().and_then(|e| e.to_str()).is_some_and(|e| OPENED_TYPES.iter().any(|known| e.eq_ignore_ascii_case(known)));
    if !listed {
        return Err("the file is not a picture or a PDF".to_owned());
    }
    if !path.is_absolute() {
        return Err("the file's place is not a full path".to_owned());
    }
    // The file DiaCraft has just written: a plain file, not a link to another.
    let meta = std::fs::symlink_metadata(path).map_err(|_| "the file is not there".to_owned())?;
    if !meta.is_file() {
        return Err("the file is not a plain file".to_owned());
    }
    Ok(())
}

/// The command that hands `path` to the system's program for its type, its streams closed: the program is the desktop's and says nothing to this one.
#[cfg(unix)]
fn command_for(path: &Path) -> Command {
    let mut command = Command::new(PROGRAM);
    command.arg(path).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    command
}

/// Starts the system's program for the type of `path` and waits for what it says. Some desktops' `xdg-open` waits for the program it starts, which is why this runs on a thread
/// of its own.
#[cfg(unix)]
fn start_program(path: &Path) -> Result<(), String> {
    let status = command_for(path).status().map_err(|e| format!("{PROGRAM} could not be started: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("{PROGRAM} ended with {status}")) }
}

/// `ShellExecute` with the verb `open` on the path, through a safe wrapper. The shell's extensions it may run want COM on the thread.
#[cfg(windows)]
fn start_program(path: &Path) -> Result<(), String> {
    use winsafe::prelude::Handle;
    use winsafe::{CoInitializeEx, HWND, co};

    let file = path.to_str().ok_or_else(|| "the file's name is not text".to_owned())?;
    let _com = CoInitializeEx(co::COINIT::APARTMENTTHREADED | co::COINIT::DISABLE_OLE1DDE).map_err(|e| e.to_string())?;
    HWND::NULL.ShellExecute("open", file, None, None, co::SW::SHOWNORMAL).map_err(|e| e.to_string())
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft/src/open_file/tests.rs"]
mod tests;
