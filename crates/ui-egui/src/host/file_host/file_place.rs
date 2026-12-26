//! The place of a file in the engine's memory, and the one rule for the name it has there: what a name may hold, how long it may be, and what a cut leaves of it.

use std::cell::Cell;
use std::path::{Path, PathBuf};

use crate::files::save_kinds::stem_of;

/// The longest name a place keeps, in bytes: a browser's file name can be any length, and a path is no place for a megabyte.
pub(super) const NAME_BYTES: usize = 160;

/// The longest type a cut name keeps, in bytes with its dot. What is longer is no type, but a sentence with a dot in it.
const TYPE_BYTES: usize = 24;

thread_local! {
    static PLACES: Cell<u64> = const { Cell::new(0) };
}

/// What the rule did to a name, beyond trimming its ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct NameChange {
    /// The name was longer than [`NAME_BYTES`] and was cut.
    pub(crate) cut: bool,
    /// A character a file name cannot hold is `_`, or nothing of the name was left and it is `file`.
    pub(crate) replaced: bool,
}

/// The path in the engine's memory for a file called `name`: `/web/N/name`, N a number no other place has, so that two files called alike never meet, and **the name never holds a separator or a
/// control character** (they become `_`) and is never empty, so the path is one name in one folder and nothing in it leads anywhere else. A long name is cut in its stem and keeps its type.
/// A name that is not the one given has `c` (cut) or `r` (a character replaced) after its number, which [`change_of`] reads.
pub fn place(name: &str) -> PathBuf {
    let n = PLACES.with(|c| {
        let n = c.get().wrapping_add(1);
        c.set(n);
        n
    });
    let (name, change) = written(name);
    PathBuf::from(format!("/web/{n}{}/{name}", mark(change)))
}

/// `name` as one file name, and what was changed to make it one: separators and control characters made `_`, ends trimmed, `file` for what is left empty or only dots, and no longer
/// than [`NAME_BYTES`].
pub(crate) fn written(name: &str) -> (String, NameChange) {
    let cleaned: String = name.chars().map(|c| if c == '/' || c == '\\' || c.is_control() { '_' } else { c }).collect();
    let replaced = cleaned != name;
    let cleaned = cleaned.trim();
    if cleaned.chars().all(|c| c == '.') {
        return ("file".to_owned(), NameChange { cut: false, replaced: true });
    }
    let long = cleaned.len() > NAME_BYTES;
    let name = if long { cut(cleaned) } else { cleaned.to_owned() };
    (name, NameChange { cut: long, replaced })
}

/// What [`place`] changed of the name of the file at `path`; nothing for a path it did not make.
pub(crate) fn change_of(path: &Path) -> NameChange {
    let folder = path.parent().filter(|folder| folder.parent() == Some(Path::new("/web")));
    let number = folder.and_then(Path::file_name).and_then(|name| name.to_str()).unwrap_or_default();
    let mark = number.trim_start_matches(|c: char| c.is_ascii_digit());
    NameChange { cut: mark.contains('c'), replaced: mark.contains('r') }
}

/// The letters [`place`] puts after the number of a place whose name it changed.
fn mark(change: NameChange) -> &'static str {
    match (change.cut, change.replaced) {
        (true, true) => "cr",
        (true, false) => "c",
        (false, true) => "r",
        (false, false) => "",
    }
}

/// `name` cut in its stem to [`NAME_BYTES`], with its type whole. **A cut makes no type out of the middle of a name**: an export reads from the type whether the drawing goes into the
/// picture, so `….drawio.svg` keeps both parts of its type, and `….drawio final.svg`, cut after `drawio`, has `_` for the dot that would make it one.
fn cut(name: &str) -> String {
    let (stem, kept) = match name.split_at_checked(stem_of(name).len()) {
        Some((stem, kept)) if kept.len() <= TYPE_BYTES => (stem, kept),
        _ => (name, ""),
    };
    let room = NAME_BYTES.saturating_sub(kept.len());
    let stem = stem.get(..stem.floor_char_boundary(room)).unwrap_or_default().trim_end();
    let short = format!("{stem}{kept}");
    match stem.split_at_checked(stem_of(&short).len()) {
        Some((own, made)) if !made.is_empty() => format!("{own}{}{kept}", made.replace('.', "_")),
        _ => short,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/host/file_host/file_place/tests.rs"]
mod tests;
