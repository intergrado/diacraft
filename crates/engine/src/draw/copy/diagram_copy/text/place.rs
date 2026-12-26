//! Where the text block of a two-dimensional shape is, and what a draw.io cell says of it.

use diacraft_doc::SheetRef;

use super::super::PX;
use super::super::apart;
use super::super::on_page::corners_of_block;
use super::super::shape::Node;
use super::Block;
use super::outside::outside;
use crate::draw::read::Reader;

/// Where the block of a two-dimensional shape is: in the box, in one of the four places outside it (as high as the box and as wide as it, or wider: a label as wide as its text that the
/// reader put there, which is written with no wrap), level in the box somewhere else or of another size (the margins say it), or anywhere else, which is counted. The block is looked at as the cell's box stands on the page, turned back by the shape's turn: the box a draw.io cell's label is laid out in, which a
/// flip does not mirror. A block that fills the `bounds` draw.io gives the label is in its place as one that fills the box is elsewhere, and any other is measured from them, since
/// draw.io takes them off itself; it gives a label outside the box none.
pub(super) fn place(reader: &Reader<'_>, node: &Node, sheet: &SheetRef, bounds: Option<[f64; 4]>, block: &mut Block, upward: bool) {
    let (w, h) = (reader.number(sheet, "Width"), reader.number(sheet, "Height"));
    let centre = node.to_page(reader, (w / 2.0, h / 2.0));
    let (sin, cos) = node.turn(reader).sin_cos();
    let corners = corners_of_block(reader, node, sheet).map(|(x, y)| {
        let (dx, dy) = (x - centre.0, y - centre.1);
        (dx * cos + dy * sin, dy * cos - dx * sin)
    });
    // The block stands level in the box or on its side, so its corners are its edges.
    let (x0, y0, x1, y1) = crate::draw::route_clear::extent(&corners);
    // The cell's box is the frame's with its sides swapped when `direction` turns it a quarter.
    let (w, h) = if node.swaps_sides() { (h.abs(), w.abs()) } else { (w.abs(), h.abs()) };
    let tol = 1e-4 + 1e-9 * w.max(h);
    let near = |a: f64, b: f64| (a - b).abs() <= tol;
    let sides = [x0 + w / 2.0, w / 2.0 - x1, h / 2.0 - y1, y0 + h / 2.0];
    if bounds.is_some_and(|bounds| sides.iter().zip(bounds).all(|(side, bound)| near(*side, bound))) {
        return;
    }
    let (across, down) = (x1 - x0, y1 - y0);
    if !(across.is_finite() && down.is_finite() && across > tol && down > tol) {
        block.moved = true;
        return;
    }
    // A block that fills the box needs no key; one outside it, of its size or longer, says where it is.
    if bounds.is_none() && near(down, h) && near(across, w) && near(x0 + x1, 0.0) && near(y0 + y1, 0.0) {
        return;
    }
    if let Some(found) = outside((w, h), [x0, y0, x1, y1], (block.quarter, upward), tol) {
        (block.outside, block.unwrapped, block.aligned) = (Some(found.keys), found.unwrapped, found.aligned);
        return;
    }
    // A block turned a quarter is written only where it fills the box or one of those places: how an editor takes margins of a turned label is not said. The words of a phase in a strip of
    // their own are a text cell of their own ([`apart`]), so they are not moved.
    if block.quarter {
        block.moved = apart::strip(reader, node, sheet).is_none();
        return;
    }
    let [left, right, top, bottom] = bounds.unwrap_or_default();
    let [from_left, from_right, from_top, from_bottom] = sides;
    block.inset = Some([from_left - left, from_right - right, from_top - top, from_bottom - bottom].map(|side| side * PX));
}
