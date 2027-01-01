//! What the status bar says of a copy that did not go whole to the system clipboard.

use diacraft_i18n::{filled, reason, tl};

/// What the status bar says when the shapes could not be put on the system clipboard at once.
pub(super) fn not_put(why: &str) -> String {
    tl!("The shapes were not put on the system clipboard: {why}").replace("{why}", &reason(why))
}

/// What the status bar says when a Copy Page as Picture could offer nothing.
pub(super) fn page_not_copied(page: &str, why: &str) -> String {
    filled(tl!("The picture of page {page} was not copied: {why}"), &[("page", page), ("why", &reason(why))])
}

/// `notes` in the display language, one after the other.
pub(super) fn joined_reasons(notes: &[String]) -> String {
    notes.iter().map(|note| reason(note)).collect::<Vec<_>>().join("; ")
}
