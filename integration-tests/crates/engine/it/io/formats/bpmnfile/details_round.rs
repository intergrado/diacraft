//! The technical details of a BPMN file there and back: through every format that a drawing is saved in and through a build
//! that does not know them, on files that nobody planned, and from entries that were made to do harm. Nothing is ever done with one.

mod composed;
mod files;
mod hostile;
mod limits;
mod older;
mod unused;

use diacraft_engine::Session;

use super::details::left;
use super::settings_round::exported;

/// The BPMN file of the drawing of `s`, whose summary says of no detail that it was left out.
#[track_caller]
fn whole(s: &mut Session) -> String {
    let (file, answer) = exported(s);
    assert_eq!(left(&answer), None, "{file}");
    file
}
