//! The words of a phase that stand in a strip of their own and read from bottom to top, as the phases of vertical swimlanes hold their titles. A turned block that is not the box has no
//! place in the label of the phase's cell, so the words are a text cell of their own over the strip, a child of the phase's cell, and draw.io moves them with it.

use std::f64::consts::FRAC_PI_2;

use diacraft_doc::SheetRef;
use diacraft_geom::kurbo::Rect;
use diacraft_mxfile::write::{Cell, Shape as Kind};

use super::PX;
use super::on_page::corners_of_block;
use super::shape::{Node, user_text};
use super::text::Label;
use crate::draw::read::Reader;
use crate::stencil::swimlane::{PHASE, ROLE_ROW};

/// Within this many drawing units a side of the block is on a side of the box.
const NEAR: f64 = 1.0e-4;

/// The box of those words, in px from the top left of the cell of the phase at `node`. `None` for any other shape, for a phase whose cell is turned or flipped (its box is not
/// the one the file says), and for one whose block does not read from bottom to top inside the box.
pub(super) fn strip(reader: &Reader<'_>, node: &Node, sheet: &SheetRef) -> Option<Rect> {
    if user_text(reader, sheet, ROLE_ROW).as_deref() != Some(PHASE) {
        return None;
    }
    let (flip_x, flip_y) = node.flips(reader);
    if flip_x || flip_y || node.turn(reader) > NEAR || (node.label_turn(reader, sheet) - FRAC_PI_2).abs() >= NEAR {
        return None;
    }
    let (w, h) = (reader.number(sheet, "Width"), reader.number(sheet, "Height"));
    let (mid_x, mid_y) = node.to_page(reader, (w / 2.0, h / 2.0));
    // The corners from the box's top left, x to the right and y down.
    let corners = corners_of_block(reader, node, sheet).map(|(x, y)| (x - mid_x + w / 2.0, mid_y - y + h / 2.0));
    let (x0, y0, x1, y1) = crate::draw::route_clear::extent(&corners);
    let inside = x0 >= -NEAR && y0 >= -NEAR && x1 <= w + NEAR && y1 <= h + NEAR;
    let room = x1 - x0 > NEAR && y1 - y0 > NEAR;
    (inside && room).then(|| Rect::new(x0 * PX, y0 * PX, x1 * PX, y1 * PX))
}

/// Moves the words of `label` into a text cell of their own over the strip of the phase at `node`, a child of the cell `parent`, which then holds none. The answer is that cell and
/// whether it fills placeholders; `None`, with `label` as it was, for a shape with no [`strip`] or with no words.
pub(super) fn words(reader: &Reader<'_>, node: &Node, sheet: &SheetRef, parent: &str, label: &mut Label) -> Option<(Cell, bool)> {
    if label.value.is_empty() {
        return None;
    }
    let strip = strip(reader, node, sheet)?;
    let mut style: Vec<(&'static str, String)> = vec![("text", String::new())];
    style.extend(label.style.iter().cloned());
    style.extend([("fillColor", "none".to_owned()), ("strokeColor", "none".to_owned())]);
    let cell = Cell {
        id: format!("{parent}_text"),
        parent: parent.to_owned(),
        label: std::mem::take(&mut label.value),
        style,
        settings: Vec::new(),
        link: None,
        shape: Kind::Vertex { x: strip.x0, y: strip.y0, width: strip.width(), height: strip.height() },
    };
    Some((cell, label.placeholders))
}
