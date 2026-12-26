//! The phases of the verdict on a hold after an edit wrote a shape's pose.

use std::collections::HashMap;

use diacraft_doc::{ShapeRef, SheetRef};

use super::super::page::is_point;
use super::super::{Anchor, Axis};
use super::{Form, ON_LINE, RowCells, Verdict, axis_of, holds_the_line, line_at, no_turn, place_of};
use crate::draw::{Pose, Reader};

/// The box, unturned, in the parent's frame (the page's), its size and the page's scale.
pub(super) struct Unturned {
    x0: f64,
    y0: f64,
    w: f64,
    h: f64,
    k: f64,
}

/// Turned by a half turn, the box is where the forms put it only when the pin is in its middle (a size that is not a number is no middle).
pub(super) fn half_turn_placed(pose: &Pose, w: f64, h: f64, k: f64) -> bool {
    let in_middle = (pose.loc.0 - w / 2.0).abs() <= ON_LINE * k && (pose.loc.1 - h / 2.0).abs() <= ON_LINE * k;
    no_turn(pose.angle) || in_middle
}

/// The box, unturned, in the parent's frame (the page's), and where on it the glued cell is.
pub(super) fn unturned_box(pose: &Pose, w: f64, h: f64, k: f64) -> Unturned {
    Unturned { x0: pose.pin.0 - pose.loc.0, y0: pose.pin.1 - pose.loc.1, w, h, k }
}

/// Whether the shape is still on the lines that hold it: the edge of each `broken` axis on its guide's, and every glued cell one that puts its edge there (`holds_the_line`:
/// told by the cell's formula first, since a value that follows the edit is not worked out yet). A shape that a file holds by a connection point may come to rest with an edge on the
/// guide, which never held it by that edge.
pub(super) fn on_its_lines(
    reader: &Reader<'_>,
    sheet: &SheetRef,
    rows: &RowCells,
    guides: &HashMap<u32, ShapeRef>,
    unturned: &Unturned,
    broken: &[Axis],
) -> bool {
    let on_its_line = |cell: &'static str, guide: u32| {
        let Some((axis, anchor)) = place_of(cell) else { return false };
        let (low, size) = if axis == Axis::X { (unturned.x0, unturned.w) } else { (unturned.y0, unturned.h) };
        let edge = match anchor {
            Anchor::Low => low,
            Anchor::Middle => low + size / 2.0,
            Anchor::High => low + size,
            Anchor::Point => return false,
        };
        line_at(reader, guides, cell, guide).is_some_and(|line| (edge - line).abs() <= ON_LINE * unturned.k)
    };
    for axis in broken {
        match glued_on(rows, *axis) {
            Some((cell, guide)) if on_its_line(cell, guide) => {}
            Some(_) => return false,
            // The free axis of a hold to one guide: its middle cell has no row.
            None if rows.len() == 1 => {}
            None => return false,
        }
    }
    rows.iter().all(|(cell, guide)| holds_the_line(reader, sheet, cell, line_at(reader, guides, cell, *guide), unturned.k))
}

/// The hold written again where the shape is, each cell with the value it holds.
pub(super) fn renewed_verdict(reader: &Reader<'_>, sheet: &SheetRef, rows: &RowCells, guides: &HashMap<u32, ShapeRef>) -> Verdict {
    let value = |cell: &str| reader.number(sheet, cell);
    match (rows.len(), glued_on(rows, Axis::X), glued_on(rows, Axis::Y)) {
        (1, Some((glued, guide)), None) | (1, None, Some((glued, guide))) => Verdict::Renew(Form::One { glued, guide, value: value(glued) }),
        (2, Some((xc, upright)), Some((yc, level))) if upright == level && guides.get(&upright).is_some_and(|at| is_point(reader, at)) => {
            Verdict::Renew(Form::Point { guide: upright, x: (xc, value(xc)), y: (yc, value(yc)) })
        }
        (2, Some((xc, upright)), Some((yc, level))) => Verdict::Renew(Form::Crossing { x: (xc, upright, value(xc)), y: (yc, level, value(yc)) }),
        _ => Verdict::Release,
    }
}

fn glued_on(rows: &RowCells, axis: Axis) -> Option<(&'static str, u32)> {
    rows.iter().find(|(cell, _)| axis_of(cell) == Some(axis)).map(|(cell, guide)| (*cell, *guide))
}
