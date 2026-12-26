//! What Change Shape does with one shape: whether it is changed, left unchanged or passed over, and the words that say why.

use diacraft_doc::{Document, SectionKey, ShapeRef, ShapeType, SheetRef};

use super::{MAX_DATA_ROWS, NewMaster, Verdict, change_graphic};
use crate::draw::read::Reader;

pub(super) fn classify(doc: &Document, at: &ShapeRef, id: u32, new: &NewMaster) -> Verdict {
    let Some(shape) = doc.shape(at) else { return Verdict::Skip(format!(crate::said!("shape {id} went away"), id = id)) };
    match shape.kind {
        ShapeType::Guide => return Verdict::Skip(format!(crate::said!("shape {id} is a guide, which has no master to change"), id = id)),
        ShapeType::Foreign => {
            return Verdict::Skip(format!(crate::said!("shape {id} is a picture or an object, which cannot be changed to a master"), id = id));
        }
        _ => {}
    }
    if shape.master_shape.is_some() {
        return Verdict::Skip(format!(
            crate::said!("shape {id} is a part of an instance of a group master: change the whole shape, or ungroup it first"),
            id = id
        ));
    }
    if shape.master == Some(new.id) {
        return Verdict::Unchanged;
    }
    if let Some(why) = change_graphic::refusal(doc, shape) {
        return Verdict::Skip(why);
    }
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    if reader.number(&sheet, "LockReplace") != 0.0 {
        return Verdict::Skip(format!(crate::said!("shape {id} is locked against swapping (LockReplace)"), id = id));
    }
    let one_d = reader.is_one_d(&sheet);
    if one_d != new.one_d {
        return Verdict::Skip(other_dimension(id, one_d, &crate::text::shown(&new.name, 64)));
    }
    let rows = reader.resolver().rows_held(&sheet, &SectionKey::new("Property", None)).unwrap_or(0);
    if rows > MAX_DATA_ROWS {
        return Verdict::Skip(format!(
            crate::said!("shape {id} holds {rows} data rows, more than the {MAX_DATA_ROWS} a change carries over"),
            id = id,
            rows = rows,
            MAX_DATA_ROWS = MAX_DATA_ROWS
        ));
    }
    Verdict::Change
}

/// The words for a shape of one dimension and a master of the other: a shape is changed only to a master of its own.
fn other_dimension(id: u32, one_d: bool, master: &str) -> String {
    if one_d {
        format!(
            crate::said!(
                "shape {id} is one-dimensional and master `{master}` is two-dimensional: a shape is changed only to a master of its own dimension"
            ),
            id = id,
            master = master
        )
    } else {
        format!(
            crate::said!(
                "shape {id} is two-dimensional and master `{master}` is one-dimensional: a shape is changed only to a master of its own dimension"
            ),
            id = id,
            master = master
        )
    }
}
