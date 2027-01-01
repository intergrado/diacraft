//! The areas of the window's words, and the two folders of lists that go by them.
//!
//! Each folder holds one file for each area, so that two branches that work on two areas change two files. The folder of the places left to do holds the lists of the
//! reasons too ([`REASON_AREAS`]). A file with another name is an error: a misspelled list would be read by nothing.

use std::io::ErrorKind;
use std::path::Path;

/// The areas of the window: each folder of lists holds a file for each, `<area>.txt`.
pub const AREAS: &[&str] = &["ribbon", "file", "dialogs", "panes", "features", "window", "commands"];

/// The areas of the reasons a person can meet: [`NOT_YET_FOLDER`] holds a file for each beside the window's, and `reasons::Lists` reads them.
pub const REASON_AREAS: &[&str] = &["reasons-cmd", "reasons-draw", "reasons-io", "reasons-readers", "reasons-window"];

/// The area with no place left to do: [`NOT_YET_FOLDER`] has no list for it.
const DONE_AREA: &str = "ribbon";

/// The folder of the lines of code whose literals the lint lets pass, each as `path :: whole line`.
pub const ALLOW_FOLDER: &str = "i18n/app/lint-allow";

/// The folder of the path prefixes under `crates/ui-egui/src/` that the lint does not judge yet.
pub const NOT_YET_FOLDER: &str = "i18n/app/not-yet";

/// The files of the window that are built for tests only, under `crates/ui-egui/src/`: no list judges them.
pub const TEST_ONLY: &[&str] = &["test_support.rs", "test_support/"];

/// The two folders of lists, read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lists {
    /// The lines of the allowlist.
    pub allow: Vec<Line>,
    /// The path prefixes that are not judged yet.
    pub not_yet: Vec<Line>,
}

/// A line of a list file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// The list file, from the root.
    pub list: String,
    /// The line in it, from 1.
    pub number: usize,
    /// The line without the blanks at its ends.
    pub text: String,
}

impl Lists {
    /// The lists of the tree at `root`. A folder or a list that is not there holds nothing, which only makes the check stricter.
    pub fn read(root: &Path) -> Result<Lists, String> {
        let left: Vec<&str> = AREAS.iter().copied().filter(|area| *area != DONE_AREA).collect();
        Ok(Lists { allow: read_folder(root, ALLOW_FOLDER, AREAS, &[])?, not_yet: read_folder(root, NOT_YET_FOLDER, &left, REASON_AREAS)? })
    }
}

/// The lines of the list file `list` that say something: not blank, not a `#` comment.
pub fn lines(list: &str, text: &str) -> Vec<Line> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|(i, line)| Line { list: list.to_owned(), number: i + 1, text: line.trim().to_owned() })
        .collect()
}

/// The lines of the lists of `folder`, a list for each of `areas`, in their order. The folder may hold the lists of the areas `beside` them too, which others read. A file
/// whose name starts with a dot is an editor's or a system's, and no list.
pub(crate) fn read_folder(root: &Path, folder: &str, areas: &[&str], beside: &[&str]) -> Result<Vec<Line>, String> {
    let names: Vec<String> = areas.iter().chain(beside).map(|area| format!("{area}.txt")).collect();
    let entries = match std::fs::read_dir(root.join(folder)) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{folder}: {e}")),
    };
    for entry in entries {
        let name = entry.map_err(|e| format!("{folder}: {e}"))?.file_name().to_string_lossy().into_owned();
        if !name.starts_with('.') && !names.contains(&name) {
            return Err(format!("{folder}/{name}: not a list of this folder, whose lists are {}", names.join(", ")));
        }
    }
    let mut found = Vec::new();
    for name in names.iter().take(areas.len()) {
        let list = format!("{folder}/{name}");
        match std::fs::read_to_string(root.join(&list)) {
            Ok(text) => found.extend(lines(&list, &text)),
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(format!("{list}: {e}")),
        }
    }
    Ok(found)
}
