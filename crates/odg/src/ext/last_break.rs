//! **The line break that ends a text**. It draws nothing: a text that ends in one shows as many lines as the text without it, and a second one shows an empty line. A
//! paragraph of a file is a line that is drawn, so the markup has none for the last line break, and DiaCraft's data on the shape says that the text has one (`diacraft:text-end`).
//! The mark is judged by the characters of the markup, as a carried text is (`fp-text`): once another program changed them, the words are the file's.
//!
//! A text of nothing but a line break has no character to be judged by: it is carried whole, as a hidden text is.

use std::sync::Arc;

use diacraft_doc::{Text, TextPart};

use super::fingerprint::plain_of;
use super::line_breaks::{LineBreaks, first_break};

/// The characters `plain` without the line break that ends them (a line feed, a carriage return, or the two as one); `None` when none does.
fn before_last(plain: &str) -> Option<&str> {
    match plain.strip_suffix('\n') {
        Some(rest) => Some(rest.strip_suffix('\r').unwrap_or(rest)),
        None => plain.strip_suffix('\r'),
    }
}

/// Whether a line break ends the text. A step for each part that shows no character is all it takes.
pub(crate) fn ends(text: Option<&Text>) -> bool {
    let shown = text.into_iter().flat_map(|text| text.parts.iter().rev()).find_map(|part| match part {
        TextPart::Chars(chars) | TextPart::Hidden(chars) | TextPart::Fld { text: chars, .. } if !chars.is_empty() => Some(chars),
        _ => None,
    });
    shown.is_some_and(|chars| chars.ends_with(['\n', '\r']))
}

/// The characters that the markup shows of a text a line break ends, as the reader gives them (each line break a line feed); `None` for a text that none ends, and for one of nothing else.
pub(crate) fn shown(text: Option<&Text>) -> Option<String> {
    let plain = plain_of(text.filter(|text| ends(Some(text)))?);
    let rest = before_last(&plain).filter(|rest| !rest.is_empty())?;
    Some(with_line_feeds(rest.to_owned()))
}

/// The characters `plain` with a line feed for each line break: a carriage return is one, and with the line feed after it the two are one. The markup has a paragraph for each, and says no more of them.
pub(crate) fn with_line_feeds(plain: String) -> String {
    if !plain.contains('\r') {
        return plain;
    }
    let mut out = String::with_capacity(plain.len());
    let mut rest = plain.as_str();
    while let Some(line) = first_break(rest) {
        out.push_str(rest.get(..line.at).unwrap_or_default());
        out.push('\n');
        rest = rest.get(line.end..).unwrap_or_default();
    }
    out.push_str(rest);
    out
}

/// Whether markup of the characters `written` leaves out the line break that ends the text, and nothing else.
pub(crate) fn left_out(text: Option<&Text>, written: &str) -> bool {
    shown(text).is_some_and(|shown| shown == written)
}

/// The characters `plain` of a text as a new shape's markup shows them: without the line break that ends them.
pub(crate) fn written(mut plain: String) -> String {
    if let Some(rest) = before_last(&plain).map(str::len) {
        plain.truncate(rest);
    }
    plain
}

/// The text the reader makes of the characters `plain` in the markup, with the line break that DiaCraft's data says (`text_end`): one run of characters, and no text at all for none.
pub(crate) fn rebuilt(plain: &str, text_end: bool) -> Option<Text> {
    let chars: Arc<str> = if text_end { Arc::from(format!("{plain}\n")) } else { Arc::from(plain) };
    (!chars.is_empty()).then(|| Text { parts: vec![TextPart::Chars(chars)], ..Default::default() })
}

/// The parts of `text` with a line feed for each line break ([`with_line_feeds`]), the two characters of one that two parts divide among them; `None` for a text with no carriage return.
pub(crate) fn parts_with_line_feeds(text: &Text) -> Option<Vec<TextPart>> {
    let characters = |part: &TextPart| match part {
        TextPart::Chars(chars) | TextPart::Hidden(chars) | TextPart::Fld { text: chars, .. } => Some(Arc::clone(chars)),
        _ => None,
    };
    if !text.parts.iter().filter_map(characters).any(|chars| chars.contains('\r')) {
        return None;
    }
    let mut breaks = LineBreaks::default();
    let part = |part: &TextPart| {
        let Some(chars) = characters(part) else { return part.clone() };
        let chars: Arc<str> = Arc::from(with_line_feeds(breaks.rest_of(&chars).to_owned()));
        match part {
            TextPart::Fld { ix, .. } => TextPart::Fld { ix: *ix, text: chars },
            TextPart::Hidden(_) => TextPart::Hidden(chars),
            _ => TextPart::Chars(chars),
        }
    };
    Some(text.parts.iter().map(part).collect())
}

/// Puts a line break at the end of the text.
pub(crate) fn add(text: &mut Text) {
    match text.parts.last_mut() {
        Some(TextPart::Chars(chars)) => *chars = Arc::from(format!("{chars}\n")),
        _ => text.parts.push(TextPart::Chars(Arc::from("\n"))),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/last_break/tests.rs"]
mod tests;
