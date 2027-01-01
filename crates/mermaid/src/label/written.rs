//! A label as it is written, without its quotes.

use std::borrow::Cow;

use diacraft_container::entity::{Decoded, html_reference_at};

use super::tag::{Effect, line_end_after, tag_at};
use super::{Entity, Lines, entity, markdown};
use crate::cursor::Cursor;
use crate::error::Refusal;
use crate::notes::{Notes, class};

/// A label as it is written, without its quotes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Written<'a> {
    raw: Cow<'a, str>,
    /// Whether it is a Markdown string.
    is_markdown: bool,
}

impl<'a> Written<'a> {
    pub(crate) fn plain(raw: &'a str) -> Written<'a> {
        Written { raw: Cow::Borrowed(raw), is_markdown: false }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.raw.is_empty()
    }

    /// The label whose quotes held `raw`: a Markdown string when it is in backticks too.
    pub(crate) fn unquoted(raw: Cow<'a, str>) -> Written<'a> {
        let inside = raw.strip_prefix('`').and_then(|rest| rest.strip_suffix('`')).map(|inside| 1..inside.len().saturating_add(1));
        match (inside, raw) {
            (None, raw) => Written { raw, is_markdown: false },
            (Some(inside), Cow::Borrowed(raw)) => Written { raw: Cow::Borrowed(raw.get(inside).unwrap_or_default()), is_markdown: true },
            (Some(inside), Cow::Owned(raw)) => Written { raw: Cow::Owned(raw.get(inside).unwrap_or_default().to_owned()), is_markdown: true },
        }
    }

    /// Reads a label in double quotes at `cursor`, after blanks and line ends. `None` when no quote stands there, and the cursor is past the blanks.
    pub(crate) fn quoted(cursor: &mut Cursor<'a>) -> Result<Option<Written<'a>>, Refusal> {
        cursor.skip_space();
        let opened = cursor.at;
        if !cursor.eat("\"") {
            return Ok(None);
        }
        let raw = cursor.take_while(|c| c != '"');
        if !cursor.eat("\"") {
            return Err(Refusal::syntax(opened, "a quote is not closed"));
        }
        Ok(Some(Written::unquoted(Cow::Borrowed(raw))))
    }

    /// The label with `tail` after it: Mermaid takes what stands after a closing quote as a part of the label.
    pub(crate) fn followed_by(self, tail: &str) -> Written<'a> {
        if tail.trim().is_empty() {
            return self;
        }
        let mut raw = self.raw.into_owned();
        raw.push_str(tail);
        Written { raw: Cow::Owned(raw), is_markdown: self.is_markdown }
    }

    /// The text the label of `owner` shows, and what of it stays as it is written is counted.
    pub(crate) fn shown(&self, owner: &str, notes: &mut Notes) -> String {
        let raw: &str = &self.raw;
        if has_tag(raw) {
            notes.add(class::LABEL_MARKUP_AS_TEXT, owner);
        }
        if has_icon(raw) {
            notes.add(class::ICON_AS_TEXT, owner);
        }
        let marks = if self.is_markdown { markdown::marks(raw) } else { Vec::new() };
        let mut line = Lines::default();
        let mut loses_format = false;
        let mut at = 0;
        while let Some(c) = raw.get(at..).and_then(|rest| rest.chars().next()).filter(|_| !line.is_cut) {
            let as_written = Some(Decoded::one(c));
            let (put, length) = match c {
                // Before the codes: a number's reference holds a `#` that would be read as one.
                '&' => html_reference_at(raw, at).map_or((as_written, 1), |(known, end)| (Some(known), end.saturating_sub(at))),
                '#' => match entity(raw, at) {
                    Some(Entity { shown: Some(known), length }) => (Some(known), length),
                    Some(Entity { shown: None, length }) => {
                        notes.add(class::ENTITY_UNKNOWN, raw.get(at..at.saturating_add(length)).unwrap_or_default());
                        (as_written, 1)
                    }
                    None => (as_written, 1),
                },
                // Many flowcharts write a line end as a program's text does.
                '\\' if raw.get(at..).is_some_and(|rest| rest.starts_with("\\n")) => (Some(Decoded::one('\n')), 2),
                // Tags are looked for in the text as it is written: a reference is a character and no tag.
                '<' => match (line_break(raw, at), tag_at(raw, at)) {
                    (Some(length), _) => (Some(Decoded::one('\n')), length),
                    (None, Some(tag)) => {
                        loses_format |= tag.effect == Effect::Format;
                        ((tag.effect == Effect::Paragraph).then(|| Decoded::one('\n')), tag.length)
                    }
                    (None, None) => (as_written, 1),
                },
                _ => (as_written.filter(|_| marks.get(at) != Some(&true)), c.len_utf8()),
            };
            put.into_iter().flatten().for_each(|c| line.put(c));
            at = at.saturating_add(length);
        }
        if loses_format {
            notes.add(class::LABEL_FORMAT_DROPPED, owner);
        }
        if line.is_cut {
            notes.add(class::LABEL_CUT, owner);
        }
        line.finish()
    }
}

/// How long the `<br>` at byte `at` of `raw` is with the line end right after it, which is the same one. `None` for another tag.
fn line_break(raw: &str, at: usize) -> Option<usize> {
    let tag = raw.get(at..)?;
    let name = tag.get(..3).filter(|name| name.eq_ignore_ascii_case("<br"))?;
    let rest = tag.get(name.len()..)?.trim_start();
    let rest = rest.strip_prefix('/').unwrap_or(rest).strip_prefix('>')?;
    tag.len().checked_sub(rest.len())?.checked_add(line_end_after(rest))
}

/// Whether `raw` holds an HTML tag that stays as text: any but `<br>` and those left out (`tag`).
fn has_tag(raw: &str) -> bool {
    let Some(last) = raw.rfind('>') else { return false };
    let mut left_out = 0;
    raw.match_indices('<').take_while(|(at, _)| *at < last).any(|(at, _)| {
        // What a tag left out holds is no tag of its own.
        if at < left_out {
            return false;
        }
        if let Some(tag) = tag_at(raw, at) {
            left_out = at.saturating_add(tag.length);
            return false;
        }
        let tag = raw.get(at.saturating_add(1)..).unwrap_or_default();
        let tag = tag.strip_prefix('/').unwrap_or(tag);
        let name = tag.bytes().take_while(u8::is_ascii_alphanumeric).count();
        let starts_with_letter = tag.bytes().next().is_some_and(|byte| byte.is_ascii_alphabetic());
        starts_with_letter && matches!(tag.as_bytes().get(name), Some(b'>' | b'/' | b' ' | b'\t' | b'\n')) && line_break(raw, at).is_none()
    })
}

/// Whether `raw` names an icon of an icon font: `fa:fa-name`, or `fab:`, `fas:`, `far:`, `fal:`, `fad:` or `fak:` for `fa:`.
fn has_icon(raw: &str) -> bool {
    raw.match_indices(":fa-").any(|(at, _)| {
        let set = raw.get(..at).unwrap_or_default();
        let named = set.strip_suffix(['b', 's', 'r', 'l', 'd', 'k']).and_then(|set| set.strip_suffix("fa")).or_else(|| set.strip_suffix("fa"));
        named.is_some_and(|before| !before.ends_with(|c: char| c.is_alphanumeric()))
    })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mermaid/src/label/written/tests.rs"]
mod tests;
