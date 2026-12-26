//! Whether the style sheets of the drawing are the ones that the file has.

use std::sync::Arc;

use diacraft_doc::{Document, Passthrough, Row, Section, Sheet, Style, places_as_new};

use crate::write::styling::left_out::STOPS;

/// Whether the style sheets of two documents are the same ones, as [`style_same`] says, in the same order.
pub(crate) fn styles_same(a: &Document, b: &Document) -> bool {
    a.styles.len() == b.styles.len() && a.styles.iter().zip(b.styles.iter()).all(|(x, y)| Arc::ptr_eq(x, y) || style_same(x, y))
}

/// Whether two style sheets are one to the writer: every field the same, but for the `.odg` data in the slot (the names, the unmapped properties and the units that the reader
/// holds): a held value is no edit (as for a shape, `own::shape_kept_same`), and a style the model made has none. **What a style keeps beside its cells is compared where a sheet with no order of its
/// cells has it**: an `.odg` holds no such order, so the file read again has an event handler after the cell it followed, and not at the place it had in a VSDX file.
pub(crate) fn style_same(old: &Style, now: &Style) -> bool {
    old.id == now.id
        && old.name == now.name
        && old.name_u == now.name_u
        && (Arc::ptr_eq(&old.sheet, &now.sheet) || sheet_same(&old.sheet, &now.sheet))
        && old.raw == now.raw
        && kept_same((&old.passthrough, &old.sheet), (&now.passthrough, &now.sheet))
        && held_same(old, now)
}

/// Whether what two style sheets hold for other formats and `.odg` is one: a style with nothing in the slot is one with an empty slot.
pub(super) fn held_same(old: &Style, now: &Style) -> bool {
    match (old.ext.get(), now.ext.get()) {
        (None, None) => true,
        (Some(a), Some(b)) => a.vsdx == b.vsdx && a.native == b.native,
        (Some(only), None) | (None, Some(only)) => only.vsdx.0.is_empty() && only.native == diacraft_doc::Kept::default(),
    }
}

/// Whether two sheets are one, whatever order their cells were read in.
fn sheet_same(old: &Sheet, now: &Sheet) -> bool {
    old == now
        || old.links == now.links
            && old.cells == now.cells
            && sections_same(&old.sections, &now.sections)
            && old.raw == now.raw
            && old.ext == now.ext
            && kept_same((&old.passthrough, old), (&now.passthrough, now))
}

/// Whether two lists of sections are one. **A read deletes the rows past those of a gradient, up to the most that a gradient of the file has**, and a save can put one with more rows
/// into the file. The style sheet that the file has read again then holds more deleted rows than the drawing's, and it is the same one.
fn sections_same(old: &[Arc<Section>], now: &[Arc<Section>]) -> bool {
    let is_of_stops = |section: &Section| section.name.as_str() == STOPS;
    let same = |(old, now): (&Arc<Section>, &Arc<Section>)| old == now || is_of_stops(old) && without_deleted_ends(old) == without_deleted_ends(now);
    old.len() == now.len() && old.iter().zip(now).all(same)
}

/// The section without the deleted rows at its end that hold nothing.
fn without_deleted_ends(section: &Section) -> Section {
    let mut left = section.clone();
    while left.rows.last().is_some_and(|row| **row == Row { ix: row.ix, del: true, ..Row::default() }) {
        left.rows.pop();
    }
    left
}

/// Whether the nodes kept beside the cells of a sheet are the same ones, each after the same cell.
fn kept_same((old, of): (&Passthrough, &Sheet), (now, by): (&Passthrough, &Sheet)) -> bool {
    old == now || places_as_new(old, &of.cells) == places_as_new(now, &by.cells)
}
