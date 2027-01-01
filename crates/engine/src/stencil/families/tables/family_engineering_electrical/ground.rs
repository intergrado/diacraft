//! **The ground signs of the delta symbols**: under the corner or the middle of the base that a Shape Data row names for the open delta, and under the lower right corner of the
//! closed delta once its menu item grounds it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Value};

use super::drawn::at;
use super::kit::{Cv, P};
use super::look::Ee;
use crate::stencil::MASTER_SHAPE_ID;
use crate::stencil::build::put_cell as put;

/// The stem of a ground sign and, for each of its three bars, how far below the stem it lies and its half length, all as shares of the width of the box. The bars are far
/// enough apart that the line of the smallest symbol leaves a gap between them.
const STEM: f64 = 0.10;
const BARS: [(f64, f64); 3] = [(0.0, 0.10), (0.085, 0.065), (0.17, 0.035)];

/// The open delta of the drawing, with the ground sign under the point the Ground row names.
pub(super) fn open_delta(c: &mut Cv) {
    c.drawing(Vec::new());
    // The view box of the drawing, and in it the lower left corner and the middle of the base.
    let (view, corner, middle) = if c.ee.facts.id.contains("-classic.") {
        ((11.81, 11.81), (0.50, 10.59), (5.905, 10.59))
    } else {
        ((19.69, 19.69), (0.70, 17.76), (9.845, 17.76))
    };
    for (position, top) in [("Common point", corner), ("Midpoint", middle)] {
        let other = c.not_is("SubType", position);
        let top = at(c, view, top);
        c.hidden_when(&other, |c| sign(c, top));
    }
}

/// The ground sign under `corner` of the closed delta, shown while its `User.Grounded` row is set.
pub(super) fn corner_ground(c: &mut Cv, corner: P) {
    let sheet = if c.ee.group() { format!("Sheet.{MASTER_SHAPE_ID}!") } else { String::new() };
    let ungrounded = format!("NOT({sheet}User.Grounded)");
    c.hidden_when(&ungrounded, |c| sign(c, corner));
}

/// A ground sign under `top`: its stem and three bars, each shorter than the one above.
fn sign(c: &mut Cv, top: P) {
    let width = c.w;
    c.line(&[top, (top.0, top.1 - width * STEM)]);
    for (below, half) in BARS {
        let y = top.1 - width * (STEM + below);
        c.line(&[(top.0 - width * half, y), (top.0 + width * half, y)]);
    }
}

/// The menu of the closed delta: the item Grounded sets `User.Grounded` and then reads Ungrounded, which clears it. A row shows in each state.
pub(super) fn menu(ee: &Ee, shape: &mut Shape) {
    if !ee.facts.id.ends_with(".3-phase-delta-1") {
        return;
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    let grounded = CellAddr::in_row("User", None, RowKey::name("Grounded"), "Value");
    put(sheet, &grounded, Cell::constant(Value::from_text("0")).with_unit("BOOL"));
    for (row, label, invisible, sets) in [("Row_1", "Grounded", "User.Grounded", 1), ("Row_2", "Ungrounded", "NOT(User.Grounded)", 0)] {
        let cell = |name: &str| CellAddr::in_row("Actions", None, RowKey::name(row), name);
        put(sheet, &cell("Menu"), Cell::constant(Value::from_text(label)).with_unit("STR"));
        let sets = format!("SETF(GetRef(User.Grounded),{sets})");
        put(sheet, &cell("Action"), Cell::with_formula(&sets, Some(Value::from_text("0"))));
        put(sheet, &cell("Invisible"), Cell::with_formula(invisible, None).with_unit("BOOL"));
    }
}
