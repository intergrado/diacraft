//! What a test puts on its pretended clipboard is read by the names that the system the test runs on gives those formats.

use serde_json::json;

use crate::edit::clipboard::clipboard_shapes::{Shared, blank, settle, window};
use crate::support::run_command;

/// Paste Special lists every format that another program put there, on each system. A Mac asks for names of its own (`public.png`, not `image/png`), so
/// content that is listed under the names of Linux alone is not there to a Mac.
#[test]
fn what_another_program_puts_there_is_read_by_the_names_of_the_system_the_test_runs_on() {
    let desk = Shared::default();
    let mut w = window(blank(), 1, &desk, false);
    desk.lock().unwrap().other_program_puts(&[
        ("image/svg+xml", b"<svg/>"),
        ("image/png", b"x"),
        ("image/bmp", b"x"),
        ("image/tiff", b"x"),
        ("image/jpeg", b"x"),
        ("text/html", b"<p>x</p>"),
        ("text/rtf", br"{\rtf1 x}"),
        ("text/plain;charset=utf-8", b"Alpha"),
        ("text/uri-list", b"file:///a"),
    ]);
    run_command(&mut w, "window.pasteSpecial", json!({}));
    settle(&mut w);
    let state = w.state().paste_special_state();
    assert_eq!(state["formats"], json!(["svg", "png", "bmp", "tiff", "jpeg", "html", "rtf", "text", "files"]), "{state}");
}
