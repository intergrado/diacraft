//! One catalog file of the website, held to the rules of the window's catalogs (`diacraft-i18n`): three columns, the same placeholders, no row twice.

use std::fmt;

use diacraft_i18n::{Catalogs, Lang, limits};
use xtask::code::i18n::report::keys_of;

/// The rows of one catalog file.
pub(super) struct Catalog {
    words: Catalogs,
    lang: Lang,
    /// Each row's context and English text, as the file writes them, in the order of the file.
    rows: Vec<(String, String)>,
}

impl Catalog {
    /// The catalog `text` of the language `code`, the file `file`. A row that the rules leave out, or a file past the numbers a catalog may be, is an error: the page would
    /// show English where the file says otherwise.
    pub(super) fn parse(file: &str, code: &str, text: &str) -> Result<Catalog, String> {
        if text.len() > limits::MAX_CATALOG_BYTES {
            return Err(format!("{file}: over {} bytes", limits::MAX_CATALOG_BYTES));
        }
        if let Some((line, _)) = text.split('\n').enumerate().find(|(_, line)| line.len() > limits::MAX_ROW_BYTES) {
            return Err(format!("{file}: line {}: over {} bytes", line.saturating_add(1), limits::MAX_ROW_BYTES));
        }
        let rows = keys_of(text);
        if rows.len() > limits::MAX_ROWS {
            return Err(format!("{file}: over {} rows", limits::MAX_ROWS));
        }
        let words = Catalogs::from_owned(code, text);
        let problems = words.problems();
        if !problems.is_empty() {
            let lines: Vec<&str> = problems.iter().map(|problem| problem.find("line ").and_then(|at| problem.get(at..)).unwrap_or(problem)).collect();
            return Err(format!("{file}: {}", lines.join("; ")));
        }
        let lang = words.lang(code).ok_or_else(|| format!("{file}: the language {code} cannot be looked up"))?;
        Ok(Catalog { words, lang, rows })
    }

    /// The translation of `english` in `context`, when the catalog has that row.
    pub(super) fn get<'a>(&'a self, context: &str, english: &'a str) -> Option<&'a str> {
        self.words.get(self.lang, context, english)
    }

    /// The rows of the file, by context and English text as the file writes them.
    pub(super) fn rows(&self) -> &[(String, String)] {
        &self.rows
    }
}

impl fmt::Debug for Catalog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Catalog").field("rows", &self.rows.len()).finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/xtask/src/site/languages/catalog/tests.rs"]
mod tests;
