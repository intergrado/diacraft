//! A row of the menu of a pane's title: its words, its check mark and the command it runs.

use serde_json::Value;

/// A row of the menu of a pane's title.
pub(super) struct MenuRow {
    /// What `ui.elements` calls it.
    pub name: String,
    /// Its words in the window's language.
    pub words: String,
    pub enabled: bool,
    pub mark: Mark,
    /// The command it runs, with its parameters.
    pub runs: (&'static str, Value),
}

/// What stands before the words of a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mark {
    /// Nothing, and no room for a mark.
    None,
    /// Room for a mark, so that the words stand under those of the rows that have one.
    Room,
    /// A check mark, on or off.
    Check(bool),
}

impl MenuRow {
    /// A row that can be pressed.
    pub(super) fn new(name: String, words: &str, mark: Mark, runs: (&'static str, Value)) -> MenuRow {
        MenuRow { name, words: words.to_owned(), enabled: true, mark, runs }
    }
}
