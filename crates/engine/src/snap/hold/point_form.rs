//! What the cells and the rows say that follow a guide point (`docs/commands/page.md`): the point's own `PinX` and `PinY`, for a shape's alignment cells and for a
//! line's end.
//!
//! The pin of a shape held there names its alignment cell first. The forms are read for the left side and the top of a shape and for a line's end; those of the other sides are ours, by the same
//! sum.

use std::sync::Arc;

use diacraft_doc::Connect;

use super::super::Axis;
use crate::draw::sheet_refs;

/// The formula of a cell of `axis` that follows the guide point `guide`.
pub(super) fn own_pin(axis: Axis, guide: u32) -> String {
    format!("Sheet.{guide}!{}", if axis == Axis::X { "PinX" } else { "PinY" })
}

/// The row `row` of a cell of `axis` that follows a guide point: it goes to the pin that the cell names, with the part that is a guide's x or its y.
pub(super) fn to_own_pin(axis: Axis, row: Connect) -> Connect {
    let (cell, part) = if axis == Axis::X { ("PinX", 1) } else { ("PinY", 2) };
    Connect { to_cell: Some(Arc::from(cell)), to_part: Some(part), ..row }
}

/// Whether the formula `source` is the pin of another shape on `axis` and nothing more.
pub(super) fn is_own_pin(axis: Axis, source: &str) -> bool {
    matches!(sheet_refs(source).as_slice(), [(_, _, id)] if source.trim().eq_ignore_ascii_case(&own_pin(axis, *id)))
}

/// The formula of the pin that follows the alignment cell `cell` of a shape held at a guide point, neither turned nor flipped on the cell's axis.
pub(super) fn pin_formula(cell: &str) -> &'static str {
    match cell {
        "AlignLeft" => "AlignLeft+LocPinX",
        "AlignCenter" => "AlignCenter-Width/2+LocPinX",
        "AlignRight" => "AlignRight-Width+LocPinX",
        "AlignBottom" => "AlignBottom+LocPinY",
        "AlignMiddle" => "AlignMiddle-Height/2+LocPinY",
        _ => "AlignTop-Height+LocPinY",
    }
}
