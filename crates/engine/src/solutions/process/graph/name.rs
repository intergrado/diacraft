//! The name of a BPMN shape: the text it shows, else its row `BpmnName` (ours); and the whole text of an annotation.

use std::borrow::Cow;

use diacraft_doc::{ShapeRef, ShapeType, TextPart};

use super::rows::Rows;
use crate::draw::{Reader, shown_parts_with, stored_parts};

/// The most characters of a name.
const MAX_NAME_CHARS: usize = 255;

/// How many levels of groups are looked down for the member that shows the name.
const MAX_LEVELS: usize = 8;

/// The most members of one group looked at, from its last, for one that is drawn.
const MAX_MEMBERS: usize = 5_000;

/// The name of the shape at `at`, whose rows are `rows`: the text it shows, else its row `BpmnName`, else nothing. A figure made of members shows its text in the last
/// one, where typing on it puts it. A line feed is a blank, and the blanks at either end are left out.
pub(super) fn name_of(reader: &Reader<'_>, at: &ShapeRef, rows: &Rows<'_, '_>) -> String {
    first_shown(reader, at, |texts| tidy(texts.iter().copied()))
        .unwrap_or_else(|| rows.text("BpmnName").map(|name| tidy([name.as_str()])).unwrap_or_default())
}

/// The whole text the shape at `at` shows, found as its name is, with its lines; nothing for a shape that shows none.
pub(crate) fn shown_lines(reader: &Reader<'_>, at: &ShapeRef) -> String {
    first_shown(reader, at, lines).unwrap_or_default()
}

/// What [`shown_lines`] of the shape at `at` reads at most: the [`text_cost`] of each text on its way down. A caller with a budget pays it before it asks.
pub(crate) fn lines_cost(reader: &Reader<'_>, at: &ShapeRef) -> usize {
    let mut cost = 0_usize;
    let mut next = Some(at.clone());
    for _ in 0..MAX_LEVELS {
        let Some(at) = next else { break };
        cost = cost.saturating_add(text_cost(reader, &at));
        next = last_drawn(reader, &at);
    }
    cost
}

/// The parts and the bytes of the text that the shape at `at` shows itself, its own or its master's. **A field of a master's text may show far more on the shape than the master holds**: the text as
/// the shape shows it counts too where it is another. It is worked out for that, so a caller with a budget asks for one text at a time, and pays for it before it goes on to the next.
pub(crate) fn text_cost(reader: &Reader<'_>, at: &ShapeRef) -> usize {
    let stored = parts_cost(stored_parts(reader.resolver(), at));
    match shown_parts_with(reader.worked(), at) {
        Cow::Borrowed(_) => stored,
        Cow::Owned(shown) => stored.saturating_add(parts_cost(&shown)),
    }
}

fn parts_cost(parts: &[TextPart]) -> usize {
    parts.iter().fold(0_usize, |cost, part| cost.saturating_add(1).saturating_add(text_in(part).map_or(0, str::len)))
}

/// What `read` makes of the text of the shape at `at`, else of its last member's, and so on down; `None` when it makes nothing of any.
fn first_shown(reader: &Reader<'_>, at: &ShapeRef, read: impl Fn(&[&str]) -> String) -> Option<String> {
    let mut at = at.clone();
    for _ in 0..MAX_LEVELS {
        let shown = shown_text(reader, &at, &read);
        if !shown.is_empty() {
            return Some(shown);
        }
        at = last_drawn(reader, &at)?;
    }
    None
}

/// The last member of the shape at `at` that is drawn.
fn last_drawn(reader: &Reader<'_>, at: &ShapeRef) -> Option<ShapeRef> {
    let shape = reader.resolver().shape(at)?;
    let drawn = shape.children.iter().enumerate().rev().take(MAX_MEMBERS).find(|(_, member)| !member.del && member.kind != ShapeType::Guide);
    Some(at.child(drawn.and_then(|(place, _)| u32::try_from(place).ok())?))
}

fn shown_text(reader: &Reader<'_>, at: &ShapeRef, read: impl Fn(&[&str]) -> String) -> String {
    let parts = shown_parts_with(reader.worked(), at);
    let texts: Vec<&str> = parts.iter().filter_map(text_in).collect();
    read(&texts)
}

/// The characters of a part of a text; `None` for a marker.
fn text_in(part: &TextPart) -> Option<&str> {
    match part {
        TextPart::Chars(chars) => Some(chars.as_ref()),
        TextPart::Fld { text, .. } => Some(text.as_ref()),
        _ => None,
    }
}

/// The texts one after the other, with a blank for each control character and separator, none at either end, at most [`MAX_NAME_CHARS`] characters.
fn tidy<'t>(texts: impl IntoIterator<Item = &'t str>) -> String {
    let blank = |c: char| c.is_whitespace() || c.is_control() || matches!(c, '\u{fffc}' | '\u{fffe}' | '\u{ffff}');
    let chars = texts.into_iter().flat_map(str::chars).map(|c| if blank(c) { ' ' } else { c });
    let name: String = chars.skip_while(|c| *c == ' ').take(MAX_NAME_CHARS).collect();
    name.trim_end().to_owned()
}

/// The texts one after the other, each line break as a line feed, any other control character and what no file can hold left out, with no blank at either end.
fn lines(texts: &[&str]) -> String {
    let text = texts.concat().replace("\r\n", "\n");
    let whole: String = text
        .chars()
        .map(|c| if matches!(c, '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}') { '\n' } else { c })
        .filter(|c| matches!(c, '\n' | '\t') || !(c.is_control() || matches!(c, '\u{fffc}' | '\u{fffe}' | '\u{ffff}')))
        .collect();
    whole.trim().to_owned()
}
