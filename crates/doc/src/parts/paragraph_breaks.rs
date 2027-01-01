//! The line breaks of a text that stand among blanks. DiaCraft draws every stretch of characters between two markers, but a program may take one of blanks and line breaks alone for the
//! indentation of a formatted file; a text that DiaCraft makes puts the `cp` in force again where the blanks and the breaks meet, so that each stands in a stretch of its own.

use std::borrow::Cow;
use std::cell::LazyCell;
use std::collections::HashSet;
use std::sync::Arc;

use super::shape::TextPart;

/// The characters that end a line.
const LINE_ENDS: [char; 2] = ['\n', '\r'];

/// Whether a stretch of characters between two markers could be taken for **the indentation of a formatted file**: blanks and line ends alone, with at least one line feed and one space.
pub fn is_indentation(stretch: &str) -> bool {
    is_blank(stretch) && stretch.contains('\n') && stretch.contains(' ')
}

/// `parts` with the `cp` marker in force put again between the blanks and the line breaks of one format, so that no stretch holds both ([`is_indentation`]). A paragraph that ends with a blank
/// in a format of its own, before one that starts in another format, has such a stretch, and so has a line of blanks. No character and no format is changed.
///
/// `stands` says of a stretch that it is a file's indentation, and stays as it is.
pub fn breaks_kept(parts: Vec<TextPart>, stands: impl FnMut(&str) -> bool) -> Vec<TextPart> {
    let divided = parts_to_divide(&parts, stands);
    if divided.is_empty() {
        return parts;
    }
    let mut out: Vec<TextPart> = Vec::with_capacity(parts.len());
    // The `Character` row in force, and whether the characters just before are line breaks, where they are of this stretch and divided.
    let (mut row, mut breaks_before) = (0_u32, None);
    for (n, part) in parts.into_iter().enumerate() {
        match &part {
            TextPart::Chars(chars) if divided.contains(&n) => {
                for piece in breaks_and_blanks(chars) {
                    let breaks = piece.starts_with(LINE_ENDS);
                    if breaks_before.is_some_and(|before| before != breaks) {
                        out.push(TextPart::Cp(row));
                    }
                    out.push(TextPart::Chars(Arc::from(piece)));
                    breaks_before = Some(breaks);
                }
                continue;
            }
            TextPart::Cp(ix) => (row, breaks_before) = (*ix, None),
            TextPart::Pp(_) | TextPart::Tp(_) | TextPart::Fld { .. } | TextPart::Chars(_) => breaks_before = None,
            TextPart::Hidden(_) | TextPart::Raw(_) | TextPart::OdfRaw(_) | TextPart::NativeRaw(_) => {}
        }
        out.push(part);
    }
    out
}

/// [`breaks_kept`] for the parts that an edit gives a text whose parts were `before`: the indentation that the text held already stays, and what the edit made is no indentation. `before` is asked
/// for only where there is such a stretch.
pub fn breaks_kept_after<'a>(parts: Vec<TextPart>, before: impl FnOnce() -> Cow<'a, [TextPart]>) -> Vec<TextPart> {
    let held = LazyCell::new(|| indentation_of(&before()));
    breaks_kept(parts, |stretch| held.contains(stretch))
}

fn is_blank(chars: &str) -> bool {
    chars.bytes().all(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r'))
}

/// A part's characters, where they are shown as they are.
fn chars_of(part: &TextPart) -> Option<&str> {
    match part {
        TextPart::Chars(chars) => Some(chars),
        _ => None,
    }
}

/// The parts from one marker or field to the next, the first of them the marker or the field. What draws nothing (a mark of the file, hidden words) ends none: a file in which it is left out has the
/// characters round it as one.
fn stretches(parts: &[TextPart]) -> impl Iterator<Item = &[TextPart]> {
    parts.chunk_by(|_, next| !matches!(next, TextPart::Cp(_) | TextPart::Pp(_) | TextPart::Tp(_) | TextPart::Fld { .. }))
}

/// What of a stretch reads as indentation: its characters, where they are blank as a whole, and else each part that is indentation by itself, as the parts are drawn one by one.
fn indentation_in(stretch: &[TextPart]) -> Vec<Cow<'_, str>> {
    let mut chars = stretch.iter().filter_map(chars_of).filter(|chars| !chars.is_empty());
    let whole = match (chars.next(), chars.next()) {
        (None, _) => return Vec::new(),
        (Some(one), None) => Cow::Borrowed(one),
        (Some(_), Some(_)) if stretch.iter().filter_map(chars_of).all(is_blank) => Cow::Owned(stretch.iter().filter_map(chars_of).collect()),
        (Some(_), Some(_)) => return stretch.iter().filter_map(chars_of).filter(|chars| is_indentation(chars)).map(Cow::Borrowed).collect(),
    };
    if is_indentation(&whole) { vec![whole] } else { Vec::new() }
}

/// Every stretch of `parts` that reads as indentation.
fn indentation_of(parts: &[TextPart]) -> HashSet<String> {
    stretches(parts).flat_map(indentation_in).map(Cow::into_owned).collect()
}

/// The numbers of the parts to divide: the blank ones of each stretch that reads as indentation and does not stand.
fn parts_to_divide(parts: &[TextPart], mut stands: impl FnMut(&str) -> bool) -> HashSet<usize> {
    let mut found = HashSet::new();
    let mut from = 0_usize;
    for stretch in stretches(parts) {
        if indentation_in(stretch).iter().any(|read| !stands(read)) {
            found.extend(stretch.iter().zip(from..).filter(|(part, _)| chars_of(part).is_some_and(is_blank)).map(|(_, n)| n));
        }
        from = from.saturating_add(stretch.len());
    }
    found
}

/// The characters of a blank part cut where blanks and line ends meet.
fn breaks_and_blanks(chars: &str) -> impl Iterator<Item = &str> {
    let mut rest = chars;
    std::iter::from_fn(move || {
        let first = rest.chars().next()?;
        let breaks = LINE_ENDS.contains(&first);
        let end = rest.find(|c| LINE_ENDS.contains(&c) != breaks).unwrap_or(rest.len());
        let (piece, after) = rest.split_at_checked(end)?;
        rest = after;
        Some(piece)
    })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/parts/paragraph_breaks/tests.rs"]
mod tests;
