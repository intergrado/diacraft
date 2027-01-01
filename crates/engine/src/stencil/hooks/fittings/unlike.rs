//! The words for the ends of a part whose size a change of its data made another than that of the end each is joined to. Nothing is refused, and no other part changes.

use diacraft_doc::{Document, SheetRef};

use super::parts::{Parts, find_part, place_in_list};
use super::take::end_words;
use super::words;
use crate::draw::Reader;
use crate::schedule::parts::user;

/// The places of the two sizes the part `id` of `page` is drawn at, that of its run and that of its branch or small end; `None` for a shape that is no part.
pub(in crate::stencil::hooks) fn sizes_of(doc: &Document, page: u32, id: u32) -> Option<(usize, usize)> {
    let (at, _) = find_part(doc, page, id)?;
    let (reader, sheet) = (Reader::new(doc), SheetRef::Shape(at));
    let place = |row: &str| place_in_list(reader.addr_number(&sheet, &user(row)));
    Some((place("N"), place("M")))
}

/// What a change of the sizes of the part `id`, which were `was`, leaves unlike: a note for each of its joined ends that is of another size than the end it is joined to.
pub(in crate::stencil::hooks) fn unlike_ends(doc: &Document, page: u32, id: u32, was: Option<(usize, usize)>) -> Vec<String> {
    if was.is_none() || sizes_of(doc, page, id) == was {
        return Vec::new();
    }
    let parts = Parts::read(doc, page, &[id]);
    let reader = Reader::new(doc);
    let mut notes: Vec<String> = Vec::new();
    for end in parts.get(id).into_iter().flat_map(|part| part.ends.iter()) {
        let Some((beyond, far)) = parts.partner((id, end.number)).and_then(|beyond| Some((beyond, parts.end(beyond)?))) else { continue };
        if far.size != end.size {
            let note = words::unlike(&end_words(&reader, &parts, (id, end.number), end.size), &end_words(&reader, &parts, beyond, far.size));
            if !notes.contains(&note) {
                notes.push(note);
            }
        }
    }
    notes
}
