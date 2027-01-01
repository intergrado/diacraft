//! The mark 0 that a save puts before the first word, which the comparison of a trip through `.diacraft` leaves out: the words stand on row 0 with the mark and without it.

use std::sync::Arc;

use diacraft_doc::{Master, Page, Shape, ShapeList, TextPart};

use super::MOST_DEPTH;

const LETTERS: u8 = 1;
const PARAGRAPHS: u8 = 2;
const TABS: u8 = 4;

/// Leaves out the marks 0 of each page of `written` that stands where a page of `saved` does.
pub(super) fn leave_out_page_marks(saved: &[Page], written: &mut [Page]) {
    for (x, y) in saved.iter().zip(written.iter_mut()) {
        if x.id == y.id {
            leave_out_zero_marks(&x.shapes, &mut y.shapes);
        }
    }
}

/// Leaves out the marks 0 of each master of `written` that stands where a master of `saved` does.
pub(super) fn leave_out_master_marks(saved: &[Master], written: &mut [Master]) {
    for (x, y) in saved.iter().zip(written.iter_mut()) {
        if x.id == y.id {
            leave_out_zero_marks(&x.shapes, &mut y.shapes);
        }
    }
}

/// Leaves out of `written` the mark 0 before the first drawn part of a shape, where `saved` has no mark of that kind there, for each shape at the same place at any depth of groups.
pub(super) fn leave_out_zero_marks(saved: &ShapeList, written: &mut ShapeList) {
    for (path, leave) in mark_changes(saved, written) {
        if let Some(shape) = shape_at_mut(written, &path)
            && let Some(text) = &shape.text
        {
            let mut changed = (**text).clone();
            changed.parts = without_zero_marks(&text.parts, leave);
            shape.text = Some(Arc::new(changed));
        }
    }
}

/// The shapes of `written` that stand where one of `saved` does and hold marks to leave out: each one's place in its groups, and the kinds to leave out.
fn mark_changes(saved: &ShapeList, written: &ShapeList) -> Vec<(Vec<usize>, u8)> {
    let mut changes = Vec::new();
    let mut work: Vec<(Vec<usize>, &ShapeList, &ShapeList)> = vec![(Vec::new(), saved, written)];
    while let Some((path, old, new)) = work.pop() {
        for (at, (a, b)) in old.iter().zip(new.iter()).enumerate() {
            if a.id != b.id {
                continue;
            }
            let saved_parts = a.text.as_deref().map_or(&[][..], |text| text.parts.as_slice());
            let leave = b.text.as_deref().map_or(0, |text| zero_marks_to_leave_out(saved_parts, &text.parts));
            if leave != 0 {
                let mut place = path.clone();
                place.push(at);
                changes.push((place, leave));
            }
            if path.len() < MOST_DEPTH && !a.children.is_empty() && !b.children.is_empty() {
                let mut deeper = path.clone();
                deeper.push(at);
                work.push((deeper, &a.children, &b.children));
            }
        }
    }
    changes
}

/// The kinds whose mark 0 stands before the first drawn part of `written` and of which `saved` has no mark there: at most one mark of a kind.
fn zero_marks_to_leave_out(saved: &[TextPart], written: &[TextPart]) -> u8 {
    let mut saved_marks = 0u8;
    for part in saved {
        if draws(part) {
            break;
        }
        if let Some((kind, _)) = mark_kind(part) {
            saved_marks |= kind;
        }
    }
    let mut leave = 0u8;
    for part in written {
        if draws(part) {
            break;
        }
        if let Some((kind, 0)) = mark_kind(part)
            && saved_marks & kind == 0
            && leave & kind == 0
        {
            leave |= kind;
        }
    }
    leave
}

/// The parts of `written` without the first mark 0 of each kind of `leave` before the first drawn part.
fn without_zero_marks(parts: &[TextPart], mut leave: u8) -> Vec<TextPart> {
    let mut out = Vec::with_capacity(parts.len());
    let mut before_words = true;
    for part in parts {
        if before_words && draws(part) {
            before_words = false;
        }
        if before_words
            && let Some((kind, 0)) = mark_kind(part)
            && leave & kind != 0
        {
            leave &= !kind;
            continue;
        }
        out.push(part.clone());
    }
    out
}

/// Whether a part draws something.
fn draws(part: &TextPart) -> bool {
    match part {
        TextPart::Chars(chars) => !chars.is_empty(),
        TextPart::Fld { .. } => true,
        _ => false,
    }
}

/// The kind of the mark that `part` is, and the row it names.
fn mark_kind(part: &TextPart) -> Option<(u8, u32)> {
    match part {
        TextPart::Cp(ix) => Some((LETTERS, *ix)),
        TextPart::Pp(ix) => Some((PARAGRAPHS, *ix)),
        TextPart::Tp(ix) => Some((TABS, *ix)),
        _ => None,
    }
}

/// The shape at `path`, copied where it is shared and then changed.
fn shape_at_mut<'a>(list: &'a mut ShapeList, path: &[usize]) -> Option<&'a mut Shape> {
    let (last, parents) = path.split_last()?;
    let mut current = list;
    for &at in parents {
        let shape = Arc::make_mut(current.get_mut(at)?);
        current = &mut shape.children;
    }
    current.get_mut(*last).map(Arc::make_mut)
}
