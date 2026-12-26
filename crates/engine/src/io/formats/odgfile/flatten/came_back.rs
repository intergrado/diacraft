//! The objects that the file lacks: copies, and those that an undo brought back into the drawing after a save took them out. The writer writes one
//! from the markup its shape keeps and from the entries that the drawing holds, so the flattening refuses only one that the drawing does not hold whole.

use diacraft_doc::{Document, Shape};
use diacraft_odg::{ShapeIndex, TEXT_OBJECT_ROW};

use super::{Basis, Flat, Flattened, Look, Work, flatten_on, is_object, keeps_an_object};

/// The words of the refusal of **an object that the file lacks and that no save writes whole**, by what it is, each with the way out. No name of the file is in them.
pub(crate) const FORM_CONTROL: &str = "an object that DiaCraft shows as a labelled box, such as a form control, cannot be written where the file lacks it: its settings are not copied. Delete it to save";
pub(crate) const OBJECT_IN_A_TEXT: &str = "a text box that is not in the file and holds an object in its text (an embedded object or a table) cannot be written: the object is not copied. Delete the text box to save";
pub(crate) const OBJECT_LACKS_A_FILE: &str = "an object that is not in the file (an embedded object or a table) cannot be written: the drawing lacks one of its files, so it is not copied. Delete it to save";

/// Whether `why` is the refusal of an object, and not of a size.
pub(crate) fn is_of_an_object(why: &str) -> bool {
    [FORM_CONTROL, OBJECT_IN_A_TEXT, OBJECT_LACKS_A_FILE].contains(&why)
}

/// Flattens the shapes of `doc` that the file `held` does not hold, and those in `before` that changed. `room` is the memory the copies may take, and
/// `flat_file` says the file is a flat one (`.fodg`). `was` is the drawing as it was last read or saved.
///
/// A shape an earlier save flattened that **has not changed since** (the very shape of the model it was made from, in a drawing whose styles, themes
/// and colours are the very ones, whose master is the very master and whose connector is glued and drawn as it was) is given the copy that save made,
/// at a step, and is not flattened again: otherwise a drawing of 45,000 new shapes saved, then 10,000 more, would be refused, since every save would
/// flatten every shape it had ever flattened. A shape of the file as it was read is never touched but for the colours a person chose
/// ([`constants`](super::constants)) and a group of it whose members were all made again ([`written_anew`](super::written_anew)). Lookups of a shape's place in the index and in what was
/// flattened are by `ID` in a map, and the copy of the document shares everything the save does not change.
///
/// **Which objects the drawing holds whole is asked once one is met that the file lacks**, and the flattening is made again with the answer: any other drawing is walked once, and pays nothing for it.
pub(crate) fn flatten(
    doc: &Document,
    held: &ShapeIndex,
    (before, was): (&Flattened, Option<&Document>),
    room: u64,
    flat_file: bool,
    look: Look,
) -> Result<Flat, String> {
    let basis = Basis::File(held, flat_file, was);
    let first = flatten_on(doc, basis, before, &mut Work::of_a_save(room, look));
    if !first.as_ref().is_err_and(|why| is_of_an_object(why)) {
        return first;
    }
    let whole = diacraft_odg::objects_held_whole(doc);
    if whole.is_empty() {
        return first;
    }
    let mut work = Work::of_a_save(room, look);
    work.held_whole = whole;
    flatten_on(doc, basis, before, &mut work)
}

/// Refuses `shape`, which the page `page` holds and the file does not, when it is an object that no save can write whole: a form control, one in a text, and one that an entry of the package is
/// missing for.
pub(super) fn check_object(shape: &Shape, page: u32, work: &mut Work) -> Result<(), String> {
    if !is_object(shape, work)? || work.held_whole.contains(&(page, shape.id)) {
        return Ok(());
    }
    let words = if holds_one_in_its_text(shape) {
        OBJECT_IN_A_TEXT
    } else if keeps_an_object(shape) {
        OBJECT_LACKS_A_FILE
    } else {
        FORM_CONTROL
    };
    Err(words.to_owned())
}

/// Whether the text of `shape` holds the frame of an object, of which the drawing keeps nothing but this row.
fn holds_one_in_its_text(shape: &Shape) -> bool {
    let rows = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "User").flat_map(|section| section.rows.iter());
    rows.filter_map(|row| row.name.as_deref()).any(|name| name == TEXT_OBJECT_ROW)
}
