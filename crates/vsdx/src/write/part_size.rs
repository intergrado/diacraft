//! **How large the pages and masters of a drawing are as the parts of a VSDX file**, for a caller that asks before a save whether a file takes them.

use std::sync::Arc;

use diacraft_doc::lang::preferred_language;
use diacraft_doc::{Document, ForeignData, Shape};
use diacraft_sheetxml::model::Allowance;

use super::foreign::objects::{object_attrs, object_element};
use super::from_model::attached::attached;
use super::from_model::held::written_new;
use super::from_model::picture_shown::as_written;
use super::run_numbers::numbered;
use super::trees::content_part::ContentPart;

/// The longest id that a relationship can be given. A save numbers the pictures that name none, and no part is larger than with this one.
const LONGEST_ID: &str = "rId4294967295";

/// The most XML items that [`as_saved`] gives one shape beyond the drawing's: the relationship to its picture, and the attributes of an object.
const MOST_ITEMS_A_FOREIGN_SHAPE: u64 = 12;
/// The bytes of one XML item that a pass gives, at the most.
pub(super) const MOST_BYTES_AN_ITEM: u64 = 32;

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

/// **What the writer can give a drawing beyond what its model holds**, for a caller that bounds the parts of a file without making one
/// ([`save_figures_in_full`](diacraft_sheetxml::model::save_figures_in_full)). Each number stands beside the pass that gives it.
#[must_use]
pub fn allowance() -> Allowance {
    use crate::pages::{layer_cells, member_pins, open_paths, own_fills, picture_cells, table_select, text_blocks, text_runs};
    Allowance {
        shape: text_blocks::MOST_ITEMS_A_SHAPE + member_pins::MOST_ITEMS_A_SHAPE + table_select::MOST_ITEMS_A_SHAPE + own_fills::MOST_ITEMS_A_SHAPE,
        path: open_paths::MOST_ITEMS_A_PATH,
        picture: picture_cells::MOST_ITEMS_A_PICTURE + MOST_ITEMS_A_FOREIGN_SHAPE,
        layer_row: layer_cells::MOST_ITEMS_A_ROW,
        row_cells: text_runs::CELLS_OF_A_ROW,
        cell: text_runs::MOST_ITEMS_A_CELL,
        row: text_runs::MOST_ITEMS_A_ROW,
        mark: text_runs::MOST_ITEMS_A_MARK,
        item_bytes: MOST_BYTES_AN_ITEM,
    }
}

/// **The most XML items, and the most bytes, of a page or master part of `doc`**, by [`content_sizes`]. `None` when the shapes of one are more than the reader takes of a part.
pub fn largest_part(doc: &Document, whole: Option<bool>) -> Option<(u64, u64)> {
    let sizes = content_sizes(doc, whole)?;
    Some(sizes.iter().fold((0, 0), |(items, bytes), part| (part.items.max(items), part.bytes.max(bytes))))
}

/// **What each page of `doc`, and then each master, is as a part of the file** that the writer makes from the model: the items that the part has, and no fewer bytes than it has (the numbers of
/// new relationships are taken to be the longest). `None` when the shapes of one are more than the reader takes of a part. It is counted by the walk that writes the part for a save, so no more than
/// one top-level shape is held as a tree. A shape that the writer refuses for another reason than a size counts its items alone: the save says why.
///
/// **`whole` says how the save makes the file.** `Some` is a file made whole from the drawing, with the [`WriteOptions::content_unchanged`](super::WriteOptions) of that save: its shapes and layers
/// are counted with the cells that the save adds for other programs. `None` is a save into the drawing's own file, which adds them to what it edits alone: they are not counted.
///
/// **The runs of the texts have the numbers that a save gives them** (`run_numbers.rs`) where a part takes the rows that this needs, and the drawing's own where it does not, as the save does.
pub fn content_sizes(doc: &Document, whole: Option<bool>) -> Option<Vec<ContentSize>> {
    let numbered = numbered(doc, None, preferred_language().as_ref());
    numbered.as_ref().and_then(|doc| sizes_of(doc, whole)).or_else(|| sizes_of(doc, whole))
}

/// [`content_sizes`] of the drawing with the numbers that its runs have.
fn sizes_of(doc: &Document, whole: Option<bool>) -> Option<Vec<ContentSize>> {
    // What the save adds and takes out is counted with the drawing.
    let fitted = crate::pages::fit_for_readers(doc, None);
    let doc = fitted.as_ref().unwrap_or(doc);
    let adds = whole.is_some_and(|content_unchanged| !super::keeps_what_it_had(doc, content_unchanged));
    let added = adds.then(|| crate::pages::for_other_programs(doc, None).0).flatten();
    let doc = added.as_ref().unwrap_or(doc);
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
