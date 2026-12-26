//! Where the index of a `Pages[...]` qualifier sits in a formula's text.
//!
//! A formula names another page by `Pages[<page>]!` before a reference or a call (`Pages[Site-2]!Sheet.9!EndY`). The parser keeps no span for the
//! index of a qualifier, so a program that must change the name a formula gives a page (a writer that renames the page, and must keep the formulas that name it) cannot ask it. [`page_index_spans`]
//! reads the text the way the parser reads a qualifier's index (one pass, no tree) and says where the bytes between the brackets are and what they name, so that the caller replaces those
//! bytes and keeps every other byte of the formula.
//!
//! **A page's name is written without quotes** (`docs/commands/sheet.md`, "The name of a page"): the program that opens a VSDX file takes `Pages[Bob's plan]!` and refuses
//! `Pages['Bob''s plan']!`, which the parser reads as the same page. [`page_index_text`] writes a name so, and [`bare_page_names`] a formula's. [`with_page_names`] gives the pages of a
//! formula other names.

use std::ops::Range;

use crate::parser::{MAX_INDEX_BYTES, MAX_NAME_BYTES};
use crate::{Formula, Index, MAX_SOURCE_BYTES, ends_degrees_literal, mentions_pages, parse, starts_name};

/// The word before the bracket, in any case.
const WORD: &[u8] = b"pages";

/// The index of a `Pages[...]` qualifier in the text of a formula: the bytes between the brackets, and what they name.
#[derive(Clone, Debug, PartialEq)]
pub struct PageIndexSpan {
    /// The bytes between `[` and `]`, blanks and quotes included: what a rewrite replaces.
    pub inside: Range<usize>,
    /// The page the bytes name, as the parser reads them: a whole number that fits is a number, a name in quotes is a name (`['2']` is the name 2), anything else is a name without the
    /// blanks at its ends.
    pub index: Index,
}

/// Every `Pages[...]` qualifier of `source`, in the order of the text. **Not found:** text in a string or in a quoted name, the word inside a longer name or after a dot (`MyPages[1]`,
/// `Prop.Pages[2]`), a bracket that is not closed, an empty index, an unquoted index of more than 256 bytes or a quoted one of more than 1,024, and the word with a blank before its bracket
/// (the parser reads no qualifier there). One pass over the text: a scan for a closing bracket or quote stops at the longest index the parser reads, so no more is found than the text holds
/// and the work is linear in its length.
pub fn page_index_spans(source: &str) -> Vec<PageIndexSpan> {
    let bytes = source.as_bytes();
    let mut out = Vec::new();
    let (mut at, mut in_text, mut in_name) = (0_usize, false, false);
    while let Some(&b) = bytes.get(at) {
        match b {
            b'"' if !in_name => {
                if in_text || !ends_degrees_literal(bytes, at) {
                    in_text = !in_text;
                }
            }
            b'\'' if !in_text => {
                if in_name || !ends_degrees_literal(bytes, at) {
                    in_name = !in_name;
                }
            }
            // An index is passed over whole, whatever it is an index of: a quote in a name written bare (`Masters[Don't]`) opens nothing.
            b'[' if !in_text && !in_name => {
                let (span, after) = index_at(source, at);
                out.extend(span.filter(|_| follows_word(source, at)));
                at = after;
                continue;
            }
            _ => {}
        }
        at += 1;
    }
    out
}

/// The index that names the page `name` in `Pages` + this: with its brackets, bare (`[Site-2]`, `[Bob's plan]`, `[2024]`) when the parser reads it so as [`page_index`], and in single
/// quotes with a quote inside doubled (`['It''s [1]']`) when it does not. A name past the longest the parser reads gives text that does not parse, which the caller finds out by parsing the
/// formula it builds.
pub fn page_index_text(name: &str) -> String {
    match bare_index(name) {
        Some(_) => format!("[{name}]"),
        None => crate::print::index_text(&Index::Name(name.into())),
    }
}

/// What the parser reads [`page_index_text`] of `name` as: a number for a name of digits (`2024`), which finds a page by its universal name alone, and the name for any other.
pub fn page_index(name: &str) -> Index {
    bare_index(name).unwrap_or_else(|| Index::Name(name.into()))
}

/// What the parser reads `name` as between brackets and without quotes, when that is the name or the number its digits are. `None` for a name that says something else there or
/// nothing: one with a `]` in it, a quote at its start or a blank at an end, one of more than 256 bytes, and one of digits after a zero (`007` is the number 7).
fn bare_index(name: &str) -> Option<Index> {
    let text = format!("[{name}]");
    let (Some(span), after) = index_at(&text, 0) else { return None };
    let same = match &span.index {
        Index::Name(read) => **read == *name,
        Index::Number(number) => number.to_string() == name,
    };
    (same && after == text.len()).then_some(span.index)
}

/// `source` with the name of each page between its brackets alone: no quotes round it (`Pages['Bob''s plan']!` is `Pages[Bob's plan]!`) and no blanks. Every other byte is kept.
///
/// `None` when each stands so already, and for a text that does not parse. **The quotes stay** round a name the parser does not read without them ([`page_index_text`]), and round one of digits
/// that is no page's universal name, which `is_universal` says: a number finds a page by that name alone.
pub fn bare_page_names(source: &str, is_universal: &dyn Fn(&str) -> bool) -> Option<Formula> {
    let text = with_page_names(source, &mut |index, held| {
        let bare = match index {
            Index::Name(name) if stands_bare(name, is_universal) => &**name,
            _ => held.trim(),
        };
        (bare != held).then(|| bare.to_owned())
    })?;
    Some(parse(&text)).filter(Formula::is_parsed)
}

/// `source` with other text between the brackets of its `Pages[...]` qualifiers. `name` is given what each one names and the bytes that say so, and answers what stands there instead, or
/// `None` for one that stays. Every other byte is kept.
///
/// `None` when each stays, and when the text would be longer than a formula may be ([`MAX_SOURCE_BYTES`]).
pub fn with_page_names(source: &str, name: &mut dyn FnMut(&Index, &str) -> Option<String>) -> Option<String> {
    if !mentions_pages(source) {
        return None;
    }
    let mut out = String::new();
    // The text before `copied` is in `out`.
    let mut copied = 0_usize;
    for PageIndexSpan { inside, index } in page_index_spans(source) {
        let Some(text) = name(&index, source.get(inside.clone())?) else { continue };
        out.push_str(source.get(copied..inside.start)?);
        out.push_str(&text);
        copied = inside.end;
        if out.len() > MAX_SOURCE_BYTES {
            return None;
        }
    }
    if copied == 0 {
        return None;
    }
    out.push_str(source.get(copied..)?);
    (out.len() <= MAX_SOURCE_BYTES).then_some(out)
}

/// Whether the page `name` is found by its name without quotes: read as a number, it is found by its universal name alone.
fn stands_bare(name: &str, is_universal: &dyn Fn(&str) -> bool) -> bool {
    match bare_index(name) {
        Some(Index::Number(_)) => is_universal(name),
        read => read.is_some(),
    }
}

/// Whether the word `Pages`, in any case and a name of its own, stands right before the `[` at `open`.
fn follows_word(source: &str, open: usize) -> bool {
    let Some(start) = open.checked_sub(WORD.len()) else { return false };
    source.as_bytes().get(start..open).is_some_and(|word| word.eq_ignore_ascii_case(WORD)) && starts_name(source, start)
}

/// The index whose `[` is at `open`, as the parser reads it, and the place to read on from: after its `]`, or after what was looked at when no `]` ends an index written bare, so
/// that a text of nothing but brackets is read once.
pub(crate) fn index_at(source: &str, open: usize) -> (Option<PageIndexSpan>, usize) {
    let inner = open + 1;
    let rest = source.get(inner..).unwrap_or_default();
    let start = inner + (rest.len() - rest.trim_start().len());
    if source.as_bytes().get(start) == Some(&b'\'') {
        return quoted_index_at(source, inner, start).map_or((None, inner), |(span, after)| (Some(span), after));
    }
    let text = source.get(start..).unwrap_or_default();
    let Some(end) = text.bytes().take(MAX_INDEX_BYTES + 1).position(|b| b == b']') else {
        return (None, start + text.len().min(MAX_INDEX_BYTES + 1));
    };
    let raw = text.get(..end).unwrap_or_default().trim();
    let index = match raw.bytes().all(|b| b.is_ascii_digit()).then(|| raw.parse::<u32>().ok()).flatten() {
        Some(number) => Index::Number(number),
        None => Index::Name(raw.into()),
    };
    let span = PageIndexSpan { inside: inner..start + end, index };
    ((!raw.is_empty()).then_some(span), start + end + 1)
}

/// The index that is the name in quotes at `start`, in the brackets that open right before `inner`, and the place after its `]`.
fn quoted_index_at(source: &str, inner: usize, start: usize) -> Option<(PageIndexSpan, usize)> {
    let (name, after) = quoted_name(source, start)?;
    let tail = source.get(after..)?;
    let close = after + (tail.len() - tail.trim_start().len());
    (source.as_bytes().get(close) == Some(&b']')).then(|| (PageIndexSpan { inside: inner..close, index: Index::Name(name.into()) }, close + 1))
}

/// The name in single quotes that starts at `start` (a quote inside it doubled), and the place after its closing quote. Not empty, and no longer than the parser reads.
fn quoted_name(source: &str, start: usize) -> Option<(String, usize)> {
    let mut name = String::new();
    let mut at = start + 1;
    loop {
        let rest = source.get(at..)?;
        let end = rest.bytes().take(MAX_NAME_BYTES + 1).position(|b| b == b'\'')?;
        name.push_str(rest.get(..end)?);
        at += end + 1;
        if source.as_bytes().get(at) == Some(&b'\'') {
            name.push('\'');
            at += 1;
        } else {
            break;
        }
        if name.len() > MAX_NAME_BYTES {
            return None;
        }
    }
    (!name.is_empty() && name.len() <= MAX_NAME_BYTES).then_some((name, at))
}
