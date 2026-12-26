//! What keeps an activity from an edit of its roles.

use std::collections::BTreeMap;

use diacraft_doc::{Document, Owner, ShapeRef, SheetRef};

use crate::draw::protect::{Lock, is_on};
use crate::draw::{Problem, Reader, layers, name_in_summary};
use crate::text::shown;

/// The most characters of a layer's name that words show.
const MAX_LAYER_CHARS: usize = 64;

/// Refuses, in words that name it, the first of the activities `at` that is on a locked layer, and then the first whose Shape Data is protected against changes: a command writes all of its
/// activities or none.
pub(super) fn refuse_locked<'a>(doc: &Document, at: impl Iterator<Item = &'a ShapeRef> + Clone) -> Result<(), Problem> {
    let reader = Reader::new(doc);
    let mut pages: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for shape in at.clone() {
        if let (Owner::Page(page), Some(held)) = (shape.owner, doc.shape(shape)) {
            pages.entry(page).or_default().push(held.id);
        }
    }
    for (page, ids) in pages {
        let Some((id, layer)) = layers::first_locked(doc, page, &ids)? else { continue };
        let locked = at.clone().find(|shape| shape.owner == Owner::Page(page) && doc.shape(shape).is_some_and(|held| held.id == id));
        let name = locked.map_or_else(|| format!("Sheet.{id}"), |shape| name_in_summary(&reader, shape));
        let layer = shown(&layer.name, MAX_LAYER_CHARS);
        return Err(Problem::failed(format!("{name} is on the locked layer {layer}, so nothing was changed. Unlock the layer first.")));
    }
    match at.clone().find(|shape| is_on(&reader, &SheetRef::Shape((*shape).clone()), Lock::CustProp)) {
        Some(shape) => {
            let name = name_in_summary(&reader, shape);
            Err(Problem::failed(format!("The Shape Data of {name} is protected against changes, so nothing was changed.")))
        }
        None => Ok(()),
    }
}
