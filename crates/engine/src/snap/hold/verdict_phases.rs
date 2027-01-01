//! The phases of the verdict on a hold after an edit wrote a shape's pose.

use std::collections::HashMap;

use diacraft_doc::{ShapeRef, SheetRef};

use super::super::Axis;
use super::super::page::is_point;
use super::stand::Stand;
use super::{AS_READ, Form, Held, ON_LINE, RowCells, Verdict, axis_of, holds_the_line, line_at, place_of};
use crate::draw::Reader;

/// Whether the shape is still on the lines that hold it: the held part of the box it aligns by, as it stands now, on its guide's for every glued cell, and every glued cell one that puts its
/// edge there (`holds_the_line`: told by the cell's formula first, since a value that follows the edit is not worked out yet). On an axis of `broken`, whose pin the edit took off its cell, the
/// line is where the guide is, and an axis with no glued cell is the free one of a hold to one guide. On any other axis the line is what the cell holds, within [`AS_READ`]. A shape that a file
/// holds by a connection point may come to rest with an edge on the guide, which never held it by that edge.
pub(super) fn on_its_lines(reader: &Reader<'_>, sheet: &SheetRef, held: &Held<'_>, stand: &Stand, (broken, k): (&[Axis], f64)) -> bool {
    let Held { rows, guides, .. } = *held;
    let on_its_line = |cell: &'static str, guide: u32| {
        let Some((axis, anchor)) = place_of(cell) else { return false };
        let (line, near) =
            if broken.contains(&axis) { (line_at(reader, guides, cell, guide), ON_LINE) } else { (Some(reader.number(sheet, cell)), AS_READ) };
        stand.part(axis, anchor).zip(line).is_some_and(|(part, line)| (part - line).abs() <= near * k)
    };
    broken.iter().all(|axis| rows.len() == 1 || glued_on(rows, *axis).is_some())
        && rows.iter().all(|(cell, guide)| on_its_line(cell, *guide) && holds_the_line(reader, sheet, cell, line_at(reader, guides, cell, *guide), k))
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
