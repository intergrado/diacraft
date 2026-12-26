//! **How large the pages and masters of a drawing are as the parts of a VSDX file**, for a caller that asks before a save whether a file takes them.

use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Shape};

use super::foreign::objects::{object_attrs, object_element};
use super::from_model::attached::attached;
use super::from_model::held::written_new;
use super::from_model::picture_shown::as_written;
use super::trees::content_part::ContentPart;

/// The longest id that a relationship can be given. A save numbers the pictures that name none, and no part is larger than with this one.
const LONGEST_ID: &str = "rId4294967295";

/// What a page or master is as a part of a VSDX file, by [`content_sizes`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContentSize {
    /// The XML items of the part.
    pub items: u64,
    /// The bytes of its text.
    pub bytes: u64,
    /// The most XML items of one row of its lists: a shape with its members, or a connect.
    pub row_items: u64,
    /// The most bytes of text of one row of its lists.
    pub row_bytes: u64,
}

/// **The most XML items, and the most bytes, of a page or master part of `doc`**, by [`content_sizes`]. `None` when the shapes of one are more than the reader takes of a part.
pub fn largest_part(doc: &Document) -> Option<(u64, u64)> {
    let sizes = content_sizes(doc)?;
    Some(sizes.iter().fold((0, 0), |(items, bytes), part| (part.items.max(items), part.bytes.max(bytes))))
}

/// **What each page of `doc`, and then each master, is as a part of the file** that the writer makes from the model: the items that the part has, and no fewer bytes than it has (the numbers of
/// new relationships are taken to be the longest). `None` when the shapes of one are more than the reader takes of a part. It is counted by the walk that writes the part for a save, so no more than
/// one top-level shape is held as a tree. A shape that the writer refuses for another reason than a size counts its items alone: the save says why.
pub fn content_sizes(doc: &Document) -> Option<Vec<ContentSize>> {
    // What the save adds and takes out is counted with the drawing.
    let fitted = crate::pages::fit_for_readers(doc, None);
    let doc = fitted.as_ref().unwrap_or(doc);
    let fresh = written_new(doc);
    let pages = doc.pages.iter().map(|page| ContentPart::of_page(page, fresh));
    let masters = doc.masters.iter().map(|master| ContentPart::of_master(master, fresh));
    let mut sizes = Vec::with_capacity(doc.pages.len().saturating_add(doc.masters.len()));
    for content in pages.chain(masters) {
        let shapes = content.shapes();
        let with_pictures = attached(shapes, 0, &mut |shape: &Arc<Shape>| Ok(as_saved(doc, shape))).ok()?;
        sizes.push(content.with_shapes(with_pictures.as_ref().unwrap_or(shapes)).size().ok()?);
    }
    Some(sizes)
}

/// The foreign data of `shape` as a save writes it, when that is another than the drawing's: with a relationship to its picture when it names none, and with the attributes of an object when it is a
/// frame of the other format that the save may carry back as one, whichever are more.
fn as_saved(doc: &Document, shape: &Arc<Shape>) -> Option<ForeignData> {
    let foreign = shape.foreign.as_ref()?;
    let media = foreign.picture.as_ref()?;
    let picture = as_written(doc, foreign, media, foreign.rel_id.is_none().then_some(LONGEST_ID));
    if object_element(shape).is_none() {
        return picture;
    }
    let mut object = picture.unwrap_or_else(|| ForeignData::clone(foreign));
    let attrs = object_attrs(shape, foreign);
    if attrs.len() > object.attrs.len() {
        object.attrs = attrs;
    }
    Some(object)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vsdx/src/write/part_size/tests.rs"]
mod tests;
