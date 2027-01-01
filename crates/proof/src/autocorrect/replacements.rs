//! The replacement list of a language: what is typed and what it becomes.
//!
//! **The file** is UTF-8 text with one row to a line: the typed text, a tab and its replacement, where `\t`, `\n` and `\\` stand for a tab, a line end and a backslash.
//! Empty lines are passed over. A file past a limit, or with a row that cannot be read, is refused whole and in words, so that nothing of it is lost by writing it again.

mod english;

use std::collections::BTreeMap;

use diacraft_prefs::words::commas;
use thiserror::Error;

/// The most rows of a list.
pub const MAX_ROWS: usize = 10_000;

/// The most characters of the typed text of a row.
pub const MAX_TYPED_CHARS: usize = 64;

/// The most characters of a replacement.
pub const MAX_REPLACEMENT_CHARS: usize = 1_024;

/// The most bytes of a list's file: 1 MiB.
pub const MAX_LIST_BYTES: usize = 1 << 20;

/// The replacement list of a language, sorted by the typed text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Replacements {
    rows: BTreeMap<String, String>,
    /// The bytes [`Replacements::write`] gives.
    bytes: usize,
}

/// Why a row is refused, in words for the person.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum RowError {
    #[error("the text to replace cannot be empty")]
    Empty,
    #[error("the text to replace is at most {MAX_TYPED_CHARS} characters")]
    TypedTooLong,
    #[error("a replacement is at most {} characters", commas(MAX_REPLACEMENT_CHARS))]
    ReplacementTooLong,
    #[error("a row holds no control character but a tab and a line end")]
    Control,
    #[error("a row is the text to replace, one tab and its replacement")]
    Tabs,
    #[error("a backslash is followed by `t`, `n` or another backslash")]
    Escape,
}

/// Why a list or a change of it is refused, in words for the person.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ListError {
    #[error("the list is not UTF-8 text")]
    NotText,
    #[error("the list would be more than {} bytes", commas(MAX_LIST_BYTES))]
    TooBig,
    #[error("the list would have more than {} rows", commas(MAX_ROWS))]
    TooMany,
    #[error("line {line}: {why}")]
    Line { line: usize, why: RowError },
    #[error(transparent)]
    Row(#[from] RowError),
}

impl Replacements {
    /// The list DiaCraft carries for a language, by its tag or its primary subtag: that of English, and an empty one for every other.
    pub fn default_for(language: &str) -> Replacements {
        let mut list = Replacements::default();
        if language.split(['-', '_']).next().is_some_and(|primary| primary.eq_ignore_ascii_case("en")) {
            for (typed, replacement) in english::ENGLISH {
                list.put((*typed).to_owned(), (*replacement).to_owned());
            }
        }
        list
    }

    /// Reads a list from the bytes of its file. Of two rows with one typed text the later counts.
    ///
    /// # Errors
    ///
    /// [`ListError`] when the file is past a limit or is not text, or one of its lines is no row.
    pub fn parse(bytes: &[u8]) -> Result<Replacements, ListError> {
        if bytes.len() > MAX_LIST_BYTES {
            return Err(ListError::TooBig);
        }
        let text = std::str::from_utf8(bytes).map_err(|_| ListError::NotText)?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut list = Replacements::default();
        let mut count = 0_usize;
        for (at, line) in text.split('\n').enumerate() {
            let line = line.strip_suffix('\r').unwrap_or(line);
            if line.trim_matches(' ').is_empty() {
                continue;
            }
            count = count.saturating_add(1);
            if count > MAX_ROWS {
                return Err(ListError::TooMany);
            }
            let (typed, replacement) = read_row(line).map_err(|why| ListError::Line { line: at.saturating_add(1), why })?;
            list.put(typed, replacement);
        }
        // A last line with no end gains one when it is written.
        if list.bytes > MAX_LIST_BYTES { Err(ListError::TooBig) } else { Ok(list) }
    }

    /// The bytes of the list's file. [`Replacements::parse`] reads them back to an equal list.
    pub fn write(&self) -> Vec<u8> {
        let mut out = String::with_capacity(self.bytes);
        for (typed, replacement) in &self.rows {
            write_text(&mut out, typed);
            out.push('\t');
            write_text(&mut out, replacement);
            out.push('\n');
        }
        out.into_bytes()
    }

    /// Adds a row, or changes the replacement of the row with this typed text.
    ///
    /// # Errors
    ///
    /// [`ListError`] when a text is past its limit or cannot stand in a row, or the list is full. The list then stays as it was.
    pub fn set(&mut self, typed: &str, replacement: &str) -> Result<(), ListError> {
        check_row(typed, replacement)?;
        let old = self.rows.get(typed).map(|old| row_bytes(typed, old));
        if old.is_none() && self.rows.len() >= MAX_ROWS {
            return Err(ListError::TooMany);
        }
        if self.bytes.saturating_sub(old.unwrap_or(0)).saturating_add(row_bytes(typed, replacement)) > MAX_LIST_BYTES {
            return Err(ListError::TooBig);
        }
        self.put(typed.to_owned(), replacement.to_owned());
        Ok(())
    }

    /// Takes the row with this typed text out. Whether there was one.
    pub fn remove(&mut self, typed: &str) -> bool {
        let Some(replacement) = self.rows.remove(typed) else { return false };
        self.bytes = self.bytes.saturating_sub(row_bytes(typed, &replacement));
        true
    }

    /// What `typed` becomes, letter for letter.
    pub fn get(&self, typed: &str) -> Option<&str> {
        self.rows.get(typed).map(String::as_str)
    }

    /// The rows, sorted by the typed text.
    pub fn rows(&self) -> impl Iterator<Item = (&str, &str)> {
        self.rows.iter().map(|(typed, replacement)| (typed.as_str(), replacement.as_str()))
    }

    /// The count of rows.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Whether the list has no row.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Puts a row in the list, in the place of the one with this typed text.
    fn put(&mut self, typed: String, replacement: String) {
        self.remove(&typed);
        self.bytes = self.bytes.saturating_add(row_bytes(&typed, &replacement));
        self.rows.insert(typed, replacement);
    }
}

/// The bytes of a row in the file: each escape is one byte longer than its character, and a tab and a line end come with the texts.
fn row_bytes(typed: &str, replacement: &str) -> usize {
    let written = |text: &str| text.len().saturating_add(text.chars().filter(|c| matches!(c, '\t' | '\n' | '\\')).count());
    written(typed).saturating_add(written(replacement)).saturating_add(2)
}

/// The typed text and the replacement of a line.
fn read_row(line: &str) -> Result<(String, String), RowError> {
    let (typed, replacement) = line.split_once('\t').ok_or(RowError::Tabs)?;
    if replacement.contains('\t') {
        return Err(RowError::Tabs);
    }
    let (typed, replacement) = (read_text(typed)?, read_text(replacement)?);
    check_row(&typed, &replacement)?;
    Ok((typed, replacement))
}

/// Whether the two texts can stand in a row.
fn check_row(typed: &str, replacement: &str) -> Result<(), RowError> {
    if typed.trim().is_empty() {
        return Err(RowError::Empty);
    }
    if typed.chars().nth(MAX_TYPED_CHARS).is_some() {
        return Err(RowError::TypedTooLong);
    }
    if replacement.chars().nth(MAX_REPLACEMENT_CHARS).is_some() {
        return Err(RowError::ReplacementTooLong);
    }
    // A carriage return at the end of a line, and a U+FEFF at the start of the file, would be lost when the file is read again.
    let refused = |c: char| (c.is_control() && !matches!(c, '\t' | '\n')) || c == '\u{feff}';
    if typed.contains(refused) || replacement.contains(refused) { Err(RowError::Control) } else { Ok(()) }
}

/// The text that `written` stands for.
fn read_text(written: &str) -> Result<String, RowError> {
    let mut out = String::with_capacity(written.len());
    let mut rest = written.chars();
    while let Some(c) = rest.next() {
        out.push(match c {
            '\\' => match rest.next() {
                Some('t') => '\t',
                Some('n') => '\n',
                Some('\\') => '\\',
                _ => return Err(RowError::Escape),
            },
            c => c,
        });
    }
    Ok(out)
}

/// Writes `text` to `out` as a row holds it.
fn write_text(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\\' => out.push_str("\\\\"),
            c => out.push(c),
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/proof/src/autocorrect/replacements/tests.rs"]
mod tests;
