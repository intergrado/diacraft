//! A writer of delimited text that holds the file in memory, one record at a time, and never past its byte cap.

use std::borrow::Cow;

use super::{Separator, Written};
use crate::encoding::UTF16_LITTLE;
use crate::{Encoding, Error, MAX_COLUMNS};

/// The most characters a field keeps: the most a cell of a spreadsheet holds.
pub const MAX_FIELD_CHARS: usize = 32_767;

/// The byte order mark that begins a file, so that a spreadsheet opens it as UTF-8 in any locale.
pub const BYTE_ORDER_MARK: [u8; 3] = [0xEF, 0xBB, 0xBF];

/// The mark that closes a field cut at [`MAX_FIELD_CHARS`].
pub const ELLIPSIS: char = '\u{2026}';

/// A writer of delimited text that holds the file in memory, one record at a time, and never past its byte cap.
#[derive(Debug)]
pub struct Writer {
    pub(crate) out: Vec<u8>,
    separator: Separator,
    cap: usize,
    width: Option<usize>,
    records: usize,
    guarded: usize,
    cut: usize,
    /// Whether the file is UTF-16 little-endian, else UTF-8.
    utf16: bool,
}

/// One field as it is written, before the quotes that enclose it.
struct Made {
    text: String,
    guarded: bool,
    cut: bool,
}

impl Writer {
    /// A writer with only the byte order mark written. `cap` is the most bytes the file may have; a cap too small for the mark is [`Error::Limit`].
    pub fn new(separator: Separator, cap: usize) -> Result<Writer, Error> {
        Writer::start(separator, cap, &BYTE_ORDER_MARK, false)
    }

    /// [`Writer::new`] for a file in UTF-16 little-endian behind its mark `FF FE`, as a program that takes no UTF-8 mark reads it. `cap` counts the bytes of
    /// the file, two or four a character. A spreadsheet may split such a file at tabs, so the guard's quote also goes after a tab or a line break inside a
    /// field when a formula follows it. A formula behind quotes of the value's own gets one more, so [`unguarded_in`] gives every value back.
    pub fn new_utf16(separator: Separator, cap: usize) -> Result<Writer, Error> {
        Writer::start(separator, cap, &UTF16_LITTLE, true)
    }

    fn start(separator: Separator, cap: usize, mark: &[u8], utf16: bool) -> Result<Writer, Error> {
        if cap < mark.len() {
            return Err(Error::Limit("file bytes"));
        }
        Ok(Writer { out: mark.to_vec(), separator, cap, width: None, records: 0, guarded: 0, cut: 0, utf16 })
    }

    /// The records written so far, the header included.
    pub fn records(&self) -> usize {
        self.records
    }

    /// Writes one record (the first is the header). A record of another width than the first, or of more than [`MAX_COLUMNS`] fields, is [`Error::Invalid`]
    /// or [`Error::Limit`]; one that would take the file past the cap is [`Error::Limit`] (`file bytes`). **A record that is refused changes nothing.**
    pub fn record<S: AsRef<str>>(&mut self, fields: &[S]) -> Result<(), Error> {
        if fields.is_empty() {
            return Err(Error::Invalid("a record has no fields"));
        }
        if fields.len() > MAX_COLUMNS {
            return Err(Error::Limit("columns"));
        }
        if self.width.is_some_and(|w| w != fields.len()) {
            return Err(Error::Invalid("a record has another number of fields than the header"));
        }
        let (start, guarded, cut) = (self.out.len(), self.guarded, self.cut);
        let written = self.fields_of(fields);
        if written.is_err() {
            self.out.truncate(start);
            self.guarded = guarded;
            self.cut = cut;
            return written;
        }
        self.width = Some(fields.len());
        self.records = self.records.saturating_add(1);
        Ok(())
    }

    fn fields_of<S: AsRef<str>>(&mut self, fields: &[S]) -> Result<(), Error> {
        let separator = self.separator.character();
        for (i, field) in fields.iter().enumerate() {
            if i > 0 {
                self.push_char(separator);
            }
            let made = field_text(field.as_ref(), self.utf16);
            self.guarded = self.guarded.saturating_add(usize::from(made.guarded));
            self.cut = self.cut.saturating_add(usize::from(made.cut));
            if fields.len() == 1 && made.text.is_empty() {
                // The reader skips a line with nothing on it, so a record's only field is written as two quotes when empty, to read back.
                self.push_str("\"\"");
            } else {
                self.push_field(&made.text, separator);
            }
            self.within_cap()?;
        }
        self.push_str("\r\n");
        self.within_cap()
    }

    fn within_cap(&self) -> Result<(), Error> {
        if self.out.len() > self.cap { Err(Error::Limit("file bytes")) } else { Ok(()) }
    }

    fn push_char(&mut self, c: char) {
        let mut buf = [0_u8; 4];
        self.push_str(c.encode_utf8(&mut buf));
    }

    /// Adds `text` to the file in its encoding.
    fn push_str(&mut self, text: &str) {
        if self.utf16 {
            self.out.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
        } else {
            self.out.extend_from_slice(text.as_bytes());
        }
    }

    fn push_field(&mut self, text: &str, separator: char) {
        if !needs_quotes(text, separator) {
            self.push_str(text);
            return;
        }
        self.push_char('"');
        for c in text.chars() {
            if c == '"' {
                self.push_char('"');
            }
            self.push_char(c);
        }
        self.push_char('"');
    }

    /// The file and its counts.
    pub fn finish(self) -> Written {
        Written { bytes: self.out, records: self.records, guarded: self.guarded, cut: self.cut }
    }
}

/// `raw` with a NUL made a blank (this crate's reader cannot read a NUL back), the guard's quote in front when a spreadsheet would run it, and at
/// most [`MAX_FIELD_CHARS`] characters. In a `utf16` file the guard also takes what follows a tab or a line break ([`guard_breaks`]), and a formula behind
/// quotes of the value's own.
fn field_text(raw: &str, utf16: bool) -> Made {
    let raw: Cow<'_, str> = if raw.contains('\0') { Cow::Owned(raw.replace('\0', " ")) } else { Cow::Borrowed(raw) };
    let starts = would_run(if utf16 { raw.trim_start_matches('\'') } else { &raw });
    let inside = if utf16 { guard_breaks(&raw) } else { None };
    let guarded = starts || inside.is_some();
    let raw: Cow<'_, str> = inside.map_or(raw, Cow::Owned);
    let mut text = String::new();
    if starts {
        text.push('\'');
    }
    let room = MAX_FIELD_CHARS.saturating_sub(text.chars().count());
    let mut chars = raw.chars();
    text.extend(chars.by_ref().take(room));
    let cut = chars.next().is_some();
    if cut {
        // The last kept character gives way to the ellipsis, so the field is exactly the cap.
        text.pop();
        text.push(ELLIPSIS);
    }
    Made { text, guarded, cut }
}

/// `text` with the guard's quote after each tab, CR or LF that a formula follows; `None` when it needs no quote there.
fn guard_breaks(text: &str) -> Option<String> {
    let mut out = String::new();
    let mut done = 0;
    for (at, _) in text.match_indices(is_break) {
        let after = at.saturating_add(1);
        if text.get(after..).is_some_and(runs_after_a_break) {
            out.push_str(text.get(done..after).unwrap_or_default());
            out.push('\'');
            done = after;
        }
    }
    (done > 0).then(|| {
        out.push_str(text.get(done..).unwrap_or_default());
        out
    })
}

/// `text` without its first `'` when what follows is a text the writer would have put it before, else `text` as it is: what an import of
/// a table this writer made does to a cell or a heading. A text that begins with a quote and no such text keeps it.
pub fn unguarded(text: &str) -> &str {
    text.strip_prefix('\'').filter(|rest| would_run(rest)).unwrap_or(text)
}

/// [`unguarded`] for a text of a file read in `encoding`. A UTF-16 file, as [`Writer::new_utf16`] makes it, also loses the quotes after tabs and line
/// breaks, and a text that holds quotes of its own before a formula keeps them.
pub fn unguarded_in(text: &str, encoding: Encoding) -> Cow<'_, str> {
    if encoding != Encoding::Utf16 {
        return Cow::Borrowed(unguarded(text));
    }
    let mut text = without_break_guards(text);
    if text.strip_prefix('\'').is_some_and(|rest| would_run(rest.trim_start_matches('\''))) {
        match &mut text {
            Cow::Borrowed(kept) => *kept = kept.get(1..).unwrap_or_default(),
            Cow::Owned(kept) => drop(kept.drain(..1)),
        }
    }
    text
}

/// `text` without the `'` after each tab, CR or LF that a formula follows.
fn without_break_guards(text: &str) -> Cow<'_, str> {
    let mut out = String::new();
    let mut done = 0;
    for (at, _) in text.match_indices(is_break) {
        let quote = at.saturating_add(1);
        if text.get(quote..).and_then(|rest| rest.strip_prefix('\'')).is_some_and(runs_after_a_break) {
            out.push_str(text.get(done..quote).unwrap_or_default());
            done = quote.saturating_add(1);
        }
    }
    if done == 0 {
        return Cow::Borrowed(text);
    }
    out.push_str(text.get(done..).unwrap_or_default());
    Cow::Owned(out)
}

/// Whether a spreadsheet may read `text` as a formula: it begins with a tab, a CR or an LF, or its first character after any blanks is one of the
/// characters that start a formula and what follows is not a plain number.
pub(super) fn would_run(text: &str) -> bool {
    text.starts_with(is_break) || starts_formula(text.trim_start_matches(char::is_whitespace))
}

/// Whether a spreadsheet that splits a file at tabs and line ends would run what follows one: past any blanks and quotes, a formula's start. A `'` is passed
/// too, so that a value's own quote gets one more.
fn runs_after_a_break(text: &str) -> bool {
    starts_formula(text.trim_start_matches(|c: char| c == '"' || c == '\'' || (c.is_whitespace() && !is_break(c))))
}

/// Whether `text` begins as a formula does and is not a plain number.
fn starts_formula(text: &str) -> bool {
    matches!(text.chars().next(), Some('=' | '+' | '-' | '@' | '\u{ff1d}' | '\u{ff0b}' | '\u{ff0d}' | '\u{ff20}')) && !is_plain_number(text)
}

/// Whether `c` is a tab or a line end: what a spreadsheet may split a file at.
fn is_break(c: char) -> bool {
    matches!(c, '\t' | '\r' | '\n')
}

/// Whether `text` as a whole is an optional sign, digits with at most one decimal point (digits on at least one side of it), and an optional exponent.
pub(super) fn is_plain_number(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut at = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
    let whole = digits_from(bytes, at);
    at = at.saturating_add(whole);
    let mut fraction = 0;
    if bytes.get(at) == Some(&b'.') {
        at = at.saturating_add(1);
        fraction = digits_from(bytes, at);
        at = at.saturating_add(fraction);
    }
    if whole == 0 && fraction == 0 {
        return false;
    }
    if matches!(bytes.get(at), Some(b'e' | b'E')) {
        at = at.saturating_add(1);
        at = at.saturating_add(usize::from(matches!(bytes.get(at), Some(b'+' | b'-'))));
        let exponent = digits_from(bytes, at);
        if exponent == 0 {
            return false;
        }
        at = at.saturating_add(exponent);
    }
    at == bytes.len()
}

/// How many ASCII digits `bytes` has in a row from `at`.
fn digits_from(bytes: &[u8], at: usize) -> usize {
    bytes.get(at..).map_or(0, |rest| rest.iter().take_while(|b| b.is_ascii_digit()).count())
}

/// Whether a field must be enclosed in double quotes: it holds the separator, a double quote, a CR or an LF, or begins or ends with a blank.
fn needs_quotes(text: &str, separator: char) -> bool {
    text.chars().any(|c| c == separator || c == '"' || c == '\r' || c == '\n')
        || text.chars().next().is_some_and(char::is_whitespace)
        || text.chars().next_back().is_some_and(char::is_whitespace)
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/data/src/csv_write/writer/kani_proofs.rs"]
mod kani_proofs;
