//! A title typed on a card that shows a second field on a line of its own (Spacious's department below the title): where one line holds characters and the other is
//! that field alone, the characters are the title, and the title's field takes their place.

use std::sync::Arc;

use diacraft_doc::{Document, Resolver, ShapeRef, SheetRef, Text, TextPart};

use super::{MAX_TEXT_PARTS, Role, field_role_at, field_row, is_line_break};

/// What a text of two lines says when one holds a typed title and the other a field of another word alone.
pub(super) struct TypedTitle {
    /// The characters of the typed line.
    pub(super) words: String,
    /// The parts with the title's field where the characters stood; the other line untouched.
    pub(super) parts: Vec<TextPart>,
}

/// The two lines of a text, with the line break between them.
struct Lines {
    first: Vec<TextPart>,
    brk: char,
    second: Vec<TextPart>,
}

/// The title typed on the shape `at` whose text is `text`, when that is two lines, one of characters and one that is a field of another word alone. `None` for any other text, so
/// that a text of three lines or more, a title of two lines, and a text whose title and other field were both typed over stay as typed.
pub(super) fn typed_title(doc: &Document, at: &ShapeRef, text: &Text) -> Option<TypedTitle> {
    if text.parts.len() > MAX_TEXT_PARTS {
        return None;
    }
    let lines = two_lines(&text.parts)?;
    let resolver = Resolver::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let is_title = |ix: u32| field_role_at(&resolver, &sheet, ix) == Some(Role::Title);
    let typed_first = if other_field_alone(&lines.second, is_title) {
        true
    } else if other_field_alone(&lines.first, is_title) {
        false
    } else {
        return None;
    };
    let typed = if typed_first { &lines.first } else { &lines.second };
    let words = chars_of(typed);
    if words.is_empty() || typed.iter().any(|part| matches!(part, TextPart::Fld { ix, .. } if !is_title(*ix))) {
        return None;
    }
    // The title's field still stands on the typed line when the words were typed beside it; else it goes back where they stand.
    let ix = if typed.iter().any(|part| matches!(part, TextPart::Fld { .. })) { None } else { Some(field_row(doc, at, Role::Title)?.0) };
    let typed = with_the_field(typed, ix, &words);
    let (mut first, second) = if typed_first { (typed, lines.second) } else { (lines.first, typed) };
    first.push(TextPart::Chars(Arc::from(lines.brk.to_string().as_str())));
    first.extend(second);
    Some(TypedTitle { words, parts: first })
}

/// `parts` split at their one line break: `None` for no break or more than one.
fn two_lines(parts: &[TextPart]) -> Option<Lines> {
    let (mut first, mut second) = (Vec::new(), Vec::new());
    let mut brk = None;
    for part in parts {
        let TextPart::Chars(chars) = part else {
            let line = if brk.is_some() { &mut second } else { &mut first };
            line.push(part.clone());
            continue;
        };
        let mut piece = String::new();
        for c in chars.chars() {
            if !is_line_break(c) {
                piece.push(c);
                continue;
            }
            if brk.is_some() {
                return None;
            }
            push_chars(&mut first, &mut piece);
            brk = Some(c);
        }
        push_chars(if brk.is_some() { &mut second } else { &mut first }, &mut piece);
    }
    Some(Lines { first, brk: brk?, second })
}

/// Adds `piece` to `line` as characters, when it holds any, and empties it.
fn push_chars(line: &mut Vec<TextPart>, piece: &mut String) {
    if !piece.is_empty() {
        line.push(TextPart::Chars(Arc::from(std::mem::take(piece).as_str())));
    }
}

fn chars_of(line: &[TextPart]) -> String {
    line.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect()
}

/// Whether `line` holds no character and exactly one field, which is not the title's.
fn other_field_alone(line: &[TextPart], is_title: impl Fn(u32) -> bool) -> bool {
    let mut fields = line.iter().filter_map(|part| if let TextPart::Fld { ix, .. } = part { Some(*ix) } else { None });
    matches!((fields.next(), fields.next()), (Some(ix), None) if !is_title(ix)) && chars_of(line).is_empty()
}

/// The typed line with its characters taken out: the title's field `ix` (when the line holds none) where the first of them stood, showing `words`, the marks as they were.
fn with_the_field(line: &[TextPart], ix: Option<u32>, words: &str) -> Vec<TextPart> {
    let at = line.iter().position(|part| matches!(part, TextPart::Chars(_))).unwrap_or(line.len());
    let mut out: Vec<TextPart> = line.iter().filter(|part| !matches!(part, TextPart::Chars(_))).cloned().collect();
    if let Some(ix) = ix {
        // No character stands before `at`, so it is the same place in `out`.
        out.insert(at.min(out.len()), TextPart::Fld { ix, text: Arc::from(words) });
    }
    out
}
