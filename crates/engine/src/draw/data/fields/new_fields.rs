//! What a save into an `.odg` file says of the fields made since the file was read.

use std::collections::HashSet;

use diacraft_doc::{Document, ShapeList};

use super::{MAX_WALK, fld_count};

/// The shapes of the pages, each by its page's `ID` and its own.
type Shapes = HashSet<(u32, u32)>;

/// How many `fld`s of the pages' shapes a save into the file writes as the text they show, had the file none of them, and whether DiaCraft's data in an `.odg` carries the text of each, walking at
/// most [`MAX_WALK`] shapes: `None` past it. **A page number, a page count and a file name have an element in the text of a new shape and in a group's words**, which are written whole; the text of
/// another shape that the file has is edited in its place. `held` is the shapes of the file; with none, the drawing is the file's own, and its shapes are given.
fn count_fields(doc: &Document, held: Option<&Shapes>) -> Option<(usize, bool, Shapes)> {
    let (mut total, mut kept, mut shapes) = (0usize, true, Shapes::new());
    let mut walked = 0usize;
    for page in doc.pages.iter() {
        let mut stack: Vec<(&ShapeList, usize)> = vec![(&page.shapes, 0)];
        while let Some(frame) = stack.last_mut() {
            let (list, at) = *frame;
            let Some(shape) = list.get(at) else {
                stack.pop();
                continue;
            };
            frame.1 = at.saturating_add(1);
            walked = walked.saturating_add(1);
            if walked > MAX_WALK {
                return None;
            }
            if held.is_none() {
                shapes.insert((page.id, shape.id));
            }
            let in_place = shape.children.is_empty() && held.is_none_or(|held| held.contains(&(page.id, shape.id)));
            let fields = if in_place { fld_count(shape) } else { diacraft_odg::fields_without_element(shape) };
            total = total.saturating_add(fields);
            kept &= fields == 0 || shape.text.as_deref().is_none_or(diacraft_odg::text_rides);
            if stack.len() < diacraft_doc::MAX_SHAPE_DEPTH {
                stack.push((&shape.children, 0));
            }
        }
    }
    Some((total, kept, shapes))
}

/// What a save into an `.odg` file says of the fields made since the file was read (`baseline`): in a text of the file, the splice writer puts a field only where the file had one, so a new one is
/// written as the text it shows, which is what another program has of it; so is one in a new shape that no element stands for ([`diacraft_odg::fields_without_element`]). **DiaCraft's data in the
/// file keeps the field** with its row, but for a text that is too long for it ([`diacraft_odg::text_rides`]): the note then says what holds the field. `None` when there is no new field, and when the drawings are too big to count.
pub(crate) fn new_fields_note(doc: &Document, baseline: Option<&Document>) -> Option<String> {
    let (before, _, held) = baseline.map_or(Some((0, true, Shapes::new())), |file| count_fields(file, None))?;
    let (now, kept, _) = count_fields(doc, baseline.map(|_| &held))?;
    let new = now.checked_sub(before).filter(|n| *n > 0)?;
    Some(if kept {
        crate::counted!(
            new,
            "{n} new field written as the text it shows: an OpenDocument drawing saved in place holds a field only where the file had one, but for the page number, page count and file name of an added shape, so another program shows the text alone, and DiaCraft keeps the field in its own data in the file (a drawing saved as a new .odg holds page number, page count, file name and date fields for another program too)",
            "{n} new fields written as the text they show: an OpenDocument drawing saved in place holds a field only where the file had one, but for the page number, page count and file name of an added shape, so another program shows the text alone, and DiaCraft keeps the fields in its own data in the file (a drawing saved as a new .odg holds page number, page count, file name and date fields for another program too)",
        )
    } else {
        crate::counted!(
            new,
            "{n} new field written as the text it shows: an OpenDocument drawing saved in place holds a field only where the file had one, but for the page number, page count and file name of an added shape (a drawing saved as a new .odg holds page number, page count, file name and date fields), and a .diacraft drawing holds them all",
            "{n} new fields written as the text they show: an OpenDocument drawing saved in place holds a field only where the file had one, but for the page number, page count and file name of an added shape (a drawing saved as a new .odg holds page number, page count, file name and date fields), and a .diacraft drawing holds them all",
        )
    })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/fields/new_fields/tests.rs"]
mod tests;
