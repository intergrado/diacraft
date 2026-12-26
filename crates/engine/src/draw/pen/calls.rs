//! The two calls that the `C` and `D` of a drawn arc's row hold: `_ELLIPSE_THETA` and `_ELLIPSE_ECC`, with the arc's axis angle and axis ratio as the row was last written and
//! the box of that moment, then the shape's `Width` and `Height`, so that a stretch of the box takes the arc with it. A box with a side of no length has no call: the row then holds plain
//! numbers. The drawing tools write them, and a drawing on from an end or an edit of the points writes them again (`edit`, `vertices/write`).

use std::sync::Arc;

use diacraft_calc::{ecc, theta};
use diacraft_doc::{Cell, CellName, Row, Value};

use super::Tool;
use crate::draw::shapeops::{CRow, share_text};

/// Which of the two cells of an elliptical arc's row hold their call, and whether the Pencil drew the row: its calls then read the angle 0 and the ratio 1 of a circle, any other row's
/// the angle and ratio it has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Calls {
    pub c: bool,
    pub d: bool,
    pub circle: bool,
}

impl Calls {
    /// What the arcs that `tool` draws hold: the Arc's and the Pencil's both calls.
    pub(crate) fn of_tool(tool: Tool) -> Calls {
        match tool {
            Tool::Arc | Tool::Pencil => Calls { c: true, d: true, circle: tool == Tool::Pencil },
            _ => Calls::default(),
        }
    }

    /// Whether the cell `name` holds its call.
    pub(crate) fn holds(self, name: &str) -> bool {
        (self.c && name == "C") || (self.d && name == "D")
    }
}

/// `row`, written for `carried` at row `ix` of the section `IX` `section` in a box of `size` (`Width` and `Height` as their cells hold them), with the calls that `held` names.
pub(crate) fn hold(row: Arc<Row>, held: Calls, carried: &CRow, size: (f64, f64), section: u32, ix: u32) -> Arc<Row> {
    let CRow::EllipticalArc { angle, ratio, .. } = carried else { return row };
    if !(held.c || held.d) {
        return row;
    }
    let axis = if held.circle { (0.0, 1.0) } else { (*angle, *ratio) };
    with_calls(row, held, axis, size, (section, ix))
}

/// The side of a box as a `Width` or `Height` written with a number holds it, to nine places.
pub(crate) fn side(size: f64) -> f64 {
    (size * 1.0e9).round() / 1.0e9
}

/// `row` with the calls that `calls` names for the axis `angle` and `ratio` in a box of `width` and `height`. With no width or no height the row keeps its numbers, `C` said in degrees.
fn with_calls(row: Arc<Row>, calls: Calls, (angle, ratio): (f64, f64), (width, height): (f64, f64), (section, ix): (u32, u32)) -> Arc<Row> {
    let mut made = (*row).clone();
    if !(width > 0.0 && height > 0.0) {
        if calls.c {
            put(&mut made, "C", Value::from_number(angle).map(|v| Cell::constant(v).with_unit("DEG")));
        }
        return Arc::new(made);
    }
    // The numbers as the formula holds them, so that what is cached is what a recalculation gives. The box of this moment is the old one, and the one of now.
    let held = |x: f64| share_text(x).parse::<f64>().unwrap_or(x);
    let resize = [held(angle), held(ratio), held(width), held(height), width, height];
    // Numbers that are no resize (a ratio of 0 or less) have no call.
    let Ok(turned) = theta(&resize) else { return row };
    let numbers = format!("{},{},{},{},Width,Height", share_text(angle), share_text(ratio), share_text(width), share_text(height));
    let c = if calls.c { turned } else { angle };
    if calls.c {
        let formula = format!("_ELLIPSE_THETA({numbers})");
        put(&mut made, "C", Some(Cell::with_formula(&formula, Value::from_number(c)).with_unit("DA")));
    }
    if calls.d {
        // The last argument is the `C` of this row, which the ratio is measured along.
        let formula = format!("_ELLIPSE_ECC({numbers},Geometry{}.C{ix})", section.saturating_add(1));
        put(&mut made, "D", Some(Cell::with_formula(&formula, Value::from_number(ecc(&resize, c).unwrap_or(ratio)))));
    }
    Arc::new(made)
}

/// Puts `cell` into the row under `name`, over the number it has. A row that cannot take another cell keeps that number, which draws the same arc until a stretch.
fn put(row: &mut Row, name: &str, cell: Option<Cell>) {
    if let Some(cell) = cell {
        row.put_cell(&CellName::new(name), cell).ok();
    }
}
