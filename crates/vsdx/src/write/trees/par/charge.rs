//! What the patch of a page or master part is charged before it is made.

use diacraft_doc::{Shape, ShapeList};

use super::pieces::largest_piece;

/// What a tree of a part is charged, in bytes of tree for each byte of the part: measured on pages of the reader's own diagram shapes (a part of 6.6 MB took 66 MB of tree and its bytes).
const TREE_PER_PART_BYTE: usize = 10;

/// The bytes of text that a shape, a cell, a row or a section new to a part is charged when the part holds none to go by. A short cell takes about as many.
const BYTES_PER_ITEM: usize = 32;

/// The bytes that the tree of a part of `bytes` bytes takes.
pub(in crate::write) fn tree_bytes(bytes: usize) -> usize {
    bytes.saturating_mul(TREE_PER_PART_BYTE)
}

/// The bytes that patching the part `bytes`, whose shapes go from `base` to `now`, holds: the text of the new part, and the tree of its largest piece. For a part that is written whole, in UTF-16,
/// the tree of all of it.
///
/// **The largest piece is measured in the part** ([`largest_piece`]) and not reckoned from the model: one element that no model shows may be nearly all of a hostile part. What is new is reckoned by
/// what the part takes for each item it has.
pub(super) fn patch_bytes(bytes: &[u8], base: &ShapeList, now: &ShapeList) -> usize {
    let Some(largest) = largest_piece(bytes) else { return tree_bytes(bytes.len()) };
    let ((held, _), (wanted, largest_wanted)) = (items(base), items(now));
    let each = bytes.len().checked_div(held).unwrap_or(BYTES_PER_ITEM);
    let new = wanted.saturating_sub(held).saturating_mul(each);
    let largest_new = largest_wanted.saturating_mul(each).min(new);
    bytes.len().saturating_add(new).saturating_add(tree_bytes(largest.saturating_add(largest_new)))
}

/// How many items the shapes of `list` and their members have, and how many the largest shape at the top of the list has with its members.
fn items(list: &ShapeList) -> (usize, usize) {
    list.iter().fold((0, 0), |(all, largest), shape| {
        let own = shape.children.walk().fold(items_of(shape), |sum, (member, _)| sum.saturating_add(items_of(member)));
        (all.saturating_add(own), largest.max(own))
    })
}

/// The items of one shape without its members: itself, and its cells, sections and rows with their cells.
fn items_of(shape: &Shape) -> usize {
    let sections = shape.sheet.sections.iter().map(|section| {
        let rows = section.rows.iter().map(|row| row.cells.len().saturating_add(1)).fold(0, usize::saturating_add);
        section.cells.len().saturating_add(rows).saturating_add(1)
    });
    sections.fold(shape.sheet.cells.len().saturating_add(1), usize::saturating_add)
}
