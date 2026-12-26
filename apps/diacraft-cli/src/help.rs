//! The help page of `diacraft-cli`: one table of what it says ([`text::PAGE`]), laid out and painted by `diacraft_usage`.
//!
//! Every word of the page is an [`Entry`] with a key (`mcp.headless`). The page, the completion scripts and the manual pages all read the
//! table, and [`describe`] gives a key's sentence to `cli.rs`, so an option is described once. A piece a person reads goes through
//! [`message`], which looks it up in the language [`language`] chose. What a person types (the names of commands and options, the usage lines,
//! the environment variables) is never translated.

pub mod language;
pub mod text;

pub use diacraft_usage::{Entry, Look};
pub use text::PAGE;

use std::borrow::Cow;

use diacraft_i18n::{help_is_translated, help_text};
use diacraft_usage::width_for;

/// The words of a piece the person reads: its translation in the language the help was asked in ([`language`]), or `english`.
pub fn message(key: &'static str, english: &'static str) -> Cow<'static, str> {
    help_text(key, english)
}

/// The sentence of the paragraph or the option the table keys `key`, on one line, or nothing when no entry has the key. The command description, and so the completion
/// scripts and the manual pages, take their words from here.
pub fn describe(key: &str) -> String {
    diacraft_usage::describe(PAGE, key, message)
}

/// The first sentence of the words of `key` ([`describe`]), without its full stop.
pub fn summary(key: &str) -> String {
    diacraft_usage::summary(PAGE, key, message)
}

/// The paragraphs of a command, in the order of the page, each on one line.
pub fn paragraphs(command: &str) -> Vec<String> {
    diacraft_usage::paragraphs(PAGE, command, message)
}

/// The page, laid out and painted as `look` says.
pub fn render(page: &[Entry], look: Look) -> String {
    diacraft_usage::render(page, look, message)
}

/// The page for a terminal of `columns` (`None`: not a terminal), painted when `colour`. In English what is no terminal gets the page as it is written; in another
/// language it is broken at the width, or at 100 columns.
pub fn page(columns: Option<usize>, colour: bool) -> String {
    let width = if help_is_translated() { Some(width_for(columns)) } else { columns };
    render(PAGE, Look { width, colour })
}

/// The page with no paint for what is not a terminal.
pub fn plain() -> String {
    page(None, false)
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-cli/src/help/tests.rs"]
mod tests;
