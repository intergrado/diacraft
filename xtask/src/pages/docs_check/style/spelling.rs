//! American spelling: the British words of the website, of Help and of the window, each with the word to write.
//!
//! The words are in [`words`]. [`help`] says which part of a file of the help tree is held to them, [`page`] which part of a page of the website, and [`list`] which part of
//! the list of the window's words. A name of a built-in stencil or shape ([`names`]) passes as it is, and so do code spans, ids, addresses and names of files.

pub mod help;
pub mod list;
pub mod page;

mod words;

use std::collections::BTreeSet;
use std::path::Path;

use crate::generators::stencils;

/// A British word of a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct British {
    /// The line it is in, the first being 1.
    pub line: usize,
    /// The word as the text has it.
    pub word: String,
    /// The word to write.
    pub write: String,
}

/// The finding as a line of a report: `path:line: ...`.
pub fn describe(path: &str, found: &British) -> String {
    format!("{path}:{}: \"{}\" is British spelling: write \"{}\"", found.line, found.word, found.write)
}

/// The names of the built-in stencils and shapes of the repository at `root` that hold a British word; none where there is no stencil index. A name of one word is a word
/// like any other ("Grey" also starts a sentence), and is not among them.
pub fn names(root: &Path) -> Result<BTreeSet<String>, String> {
    let stencils = stencils::names::read(&root.join(stencils::INDEX)).map_err(|e| format!("spelling: {e}"))?;
    let all = stencils.into_values().flat_map(|stencil| std::iter::once(stencil.title).chain(stencil.names));
    Ok(all.filter(|name| name.contains(' ') && holds_british(name)).collect())
}

/// Whether American English writes a word of `name` in another way.
fn holds_british(name: &str) -> bool {
    !of_line(1, name, &BTreeSet::new()).is_empty()
}

/// The British words of `text`, which stands in the line `line`: the words a reader sees, with no marks of its format. `names` are the names that pass.
fn of_line(line: usize, text: &str, names: &BTreeSet<String>) -> Vec<British> {
    let text = without_names(text, names);
    let runs = text.split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | '[' | ']' | '"' | '\u{201c}' | '\u{201d}'));
    let words = runs.filter(|run| !is_address(run)).flat_map(|run| run.split(|c: char| !c.is_alphabetic()));
    words.filter_map(|word| words::american(word).map(|write| British { line, word: word.to_owned(), write })).collect()
}

/// `text` with a space in the place of each of `names` that stands in it as words of its own.
fn without_names(text: &str, names: &BTreeSet<String>) -> String {
    let mut out = text.to_owned();
    for name in names.iter().filter(|name| !name.is_empty()) {
        let mut from = 0;
        while let Some(at) = out.get(from..).and_then(|rest| rest.find(name.as_str())).map(|at| from.saturating_add(at)) {
            let end = at.saturating_add(name.len());
            let joined = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
            let inside =
                joined(out.get(..at).and_then(|before| before.chars().next_back())) || joined(out.get(end..).and_then(|after| after.chars().next()));
            if inside {
                from = end;
            } else {
                out.replace_range(at..end, " ");
                from = at.saturating_add(1);
            }
        }
    }
    out
}

/// Whether `run`, a piece of text with no white space, is an address or the name of a file: a full stop with a letter or a digit on both sides.
fn is_address(run: &str) -> bool {
    let inner = |at: usize| {
        let before = run.get(..at).and_then(|text| text.chars().next_back());
        let after = run.get(at.saturating_add(1)..).and_then(|text| text.chars().next());
        before.is_some_and(char::is_alphanumeric) && after.is_some_and(char::is_alphanumeric)
    };
    run.contains("://") || run.match_indices('.').any(|(at, _)| inner(at))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/xtask/src/pages/docs_check/style/spelling/tests.rs"]
mod tests;
