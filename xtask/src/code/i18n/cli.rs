//! The words of the two programs' help pages, which are rows of the list too, of the context `cli`.
//!
//! The pages are the tables of `diacraft-cli`'s `help/text.rs` and `diacraft`'s `args/usage.rs`. Every piece a person reads stands in `n_!`, and a row's English
//! is the piece on one line, as the programs look it up. A `// i18n:` comment before the first line of code of a file is a note on every row of it.

use std::path::Path;

use diacraft_i18n::{HELP_CONTEXT, one_line};

use super::extract::Rows;
use super::source::{Literal, literals};

/// The files that hold the help pages.
pub const FILES: &[&str] = &["apps/diacraft-cli/src/help/text.rs", "apps/diacraft/src/args/usage.rs"];

/// The most characters of a text that a problem shows.
const MOST_SHOWN: usize = 60;

/// The text of each of [`FILES`] that the tree under `root` has, with its path. A file that is not there gives none: a tree of a test need not hold them.
pub fn read(root: &Path) -> Result<Vec<(String, String)>, String> {
    let mut files = Vec::new();
    for path in FILES {
        match std::fs::read_to_string(root.join(path)) {
            Ok(text) => files.push(((*path).to_owned(), text)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("{path}: {e}")),
        }
    }
    Ok(files)
}

/// Adds to `rows` a row of the context [`HELP_CONTEXT`] for each text of `files` that stands in `n_!`.
pub fn add(rows: &mut Rows, files: &[(String, String)]) {
    for (path, text) in files {
        let general = header_notes(text);
        for literal in literals(text).iter().filter(|literal| is_marked(literal)) {
            let row = rows.entry((HELP_CONTEXT.to_owned(), one_line(&literal.text))).or_default();
            row.places.insert(path.clone());
            row.notes.extend(general.iter().cloned());
            row.notes.extend(literal.note.clone());
        }
    }
}

/// The words of `files` that a person reads and that stand in no `n_!`. A key, a label and a usage line are names and are not words.
pub fn problems(files: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    for (path, text) in files {
        for literal in literals(text) {
            if !literal.text.chars().any(char::is_alphabetic) || is_marked(&literal) || is_a_name(&literal) {
                continue;
            }
            let shown: String = literal.text.chars().take(MOST_SHOWN).collect();
            problems.push(format!("{path}:{}: {shown:?} is a word of the help that stands in no n_!", literal.line));
        }
    }
    problems
}

/// The `// i18n:` comments before the first line of code of `text`.
fn header_notes(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .take_while(|line| line.is_empty() || line.starts_with("//"))
        .filter_map(|line| line.strip_prefix("// i18n:").map(|note| note.trim().to_owned()))
        .collect()
}

fn is_marked(literal: &Literal) -> bool {
    literal.callee() == "n_!" && literal.call().is_some_and(|call| call.arg == 0)
}

/// Whether `literal` is what a maker of the tables takes as a name: a key, a label, a usage line.
fn is_a_name(literal: &Literal) -> bool {
    let Some(arg) = literal.call().map(|call| call.arg) else { return false };
    matches!(
        (literal.callee(), arg),
        ("heading" | "lead" | "usage" | "para" | "para_goes_on" | "row" | "variable", 0) | ("row" | "variable", 2) | ("synopsis", 0) | ("usage", 2)
    )
}
