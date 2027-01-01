//! The solid marks of the figures that have some: a filled arrowhead or triangle in the line's colour, which the one fill of a shape cannot draw beside its white areas, so a
//! member over the shape's box draws it. A mark that a choice of the menu takes away is hidden by the same `User` cells as the lines under it.

use std::sync::Arc;

use diacraft_doc::{Cell, Shape};

use crate::stencil::family_general::figure::{Member, Path, grouped};
use crate::stencil::{MASTER_SHAPE_ID, put};

/// The triangle of a datum, filled on the drop; Alternate Symbol leaves the open one that the figure's words draw.
const DATUM: [Mark; 1] = [Mark { hidden: "Sheet.5!User.AlternateSymbol=1", corners: [(0.172, 0.013), (0.828, 0.013), (0.5, 0.238)] }];

/// The head of a runout, open on the drop (the figure's words) and solid for Alternate Symbol.
const RUNOUT: [Mark; 1] = [Mark { hidden: "Sheet.5!User.AlternateSymbol=0", corners: [(0.694, 0.868), (0.972, 0.959), (0.826, 0.568)] }];

/// The filled head of the recorder's slanted arrow: 1.4 mm long and as wide, in the metric box of 12 mm by 6 mm.
const RECORDER: [Mark; 1] = [Mark { hidden: "0", corners: [(0.2, 0.8), (0.227_330_4, 0.544_916_2), (0.318_431_8, 0.690_678_4)] }];

/// The head of the arrow in a gauge's dial: the large dial, and the small one of Differential Gauge, which has its second connection below.
const GAUGE: [Mark; 2] = [
    Mark { hidden: "Sheet.5!User.Meter=3", corners: [(0.222, 0.297), (0.285, 0.536), (0.401, 0.38)] },
    Mark { hidden: "Sheet.5!User.Meter<>3", corners: [(0.296, 0.394), (0.329, 0.519), (0.39, 0.438)] },
];

/// The energy triangles of a pump or motor, at the two ports: out of the dial for a pump, into it for a motor, one of each for a pump-motor. Solid for a hydraulic part; a pneumatic
/// one keeps the open triangles of the figure's words.
const PUMP: [Mark; 4] = [
    Mark { hidden: "OR(Sheet.5!User.Pneumatic=1,Sheet.5!User.Machine=2)", corners: [(0.597, 0.325), (0.741, 0.5), (0.597, 0.675)] },
    Mark { hidden: "OR(Sheet.5!User.Pneumatic=1,Sheet.5!User.Machine>1)", corners: [(0.403, 0.325), (0.259, 0.5), (0.403, 0.675)] },
    Mark { hidden: "OR(Sheet.5!User.Pneumatic=1,Sheet.5!User.Machine<>2)", corners: [(0.725, 0.325), (0.581, 0.5), (0.725, 0.675)] },
    Mark { hidden: "OR(Sheet.5!User.Pneumatic=1,Sheet.5!User.Machine<2)", corners: [(0.275, 0.325), (0.419, 0.5), (0.275, 0.675)] },
];

/// A triangle in shares of the box, and the condition under which it is not drawn (a formula of the group's cells; `""`: it is always drawn).
struct Mark {
    hidden: &'static str,
    corners: [(f64, f64); 3],
}

/// The solid marks of the master `id`, if its figure has some.
fn marks_of(id: &str) -> Option<&'static [Mark]> {
    Some(match id {
        "me-gdt.datum-new" => &DATUM,
        "me-gdt.circular-runout" => &RUNOUT,
        "pe-instruments.indicator-recorder" => &RECORDER,
        "me-fluid-power-equipment.pressure-gauge" => &GAUGE,
        "me-fluid-power-equipment.pump-motor-1" | "me-fluid-power-equipment.pump-motor-2" => &PUMP,
        _ => return None,
    })
}

/// Adds the member that draws the solid marks of the master `id` over `shape`, which keeps its own figure under it.
pub(super) fn after(id: &str, shape: &mut Shape) {
    // A junction dot has its line's colour for a fill, so that the drawing's solid disc is the shape's own: one shape, as the line of no length that it is.
    if id == "me-fluid-power-valve-assembly.junction-dot" {
        let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
        put(cells, "FillForegnd", Cell::with_formula("LineColor", None));
        put(cells, "FillPattern", Cell::with_formula("1", None));
        return;
    }
    let Some(marks) = marks_of(id) else { return };
    // The dial of a pump or motor is filled, so that it hides the line under it, though a shape along a line paints no fill of its own.
    if id.starts_with("me-fluid-power-equipment.pump-motor") {
        put(&mut Arc::make_mut(&mut shape.sheet).cells, "FillPattern", Cell::with_formula("1", None));
    }
    let paths = marks.iter().map(|mark| Path::shares(&mark.corners).unlined().hidden_when(mark.hidden)).collect();
    let member = Member::new("Solid", paths)
        .cell("FillForegnd", Cell::with_formula(&format!("Sheet.{MASTER_SHAPE_ID}!LineColor"), None))
        .cell("FillPattern", Cell::with_formula("1", None))
        .cell("LinePattern", Cell::with_formula("0", None));
    grouped(shape, &[member]);
    let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
    // A group draws its own figure over its members otherwise.
    put(cells, "DisplayMode", Cell::with_formula("1", None));
    // The shape was one piece, and is one for the pointer still.
    put(cells, "SelectMode", Cell::with_formula("0", None));
}
