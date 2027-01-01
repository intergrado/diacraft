//! The figures drawn along the line of a one-dimensional master that is not routed: the Activation's bar with its points, and the arcs and loops of Data Flow's four arrows.
//!
//! An arrow of Data Flow lies in a frame along its ends, which stand half way up its height. An arc bows to one side by a quarter of its length; a loop goes down and comes
//! back, as wide as its ends are apart. Glued to two places of one shape, the loop leaves that shape and returns to it.

use diacraft_doc::Shape;

use super::forms::rect;
use super::lifeline::STEP_MM;
use crate::stencil::family_general::figure::{self, E, Facts, Path, Pen, f, h, mm, w};
use crate::stencil::meta::Units;

/// The arrows: the two arcs, then the loop as high as 1.3 times its width, then the loop as wide as 1.3 times its height.
const FLOWS: [Flow; 4] = [
    Flow { id: "data-flow.center-to-center-1", reach: 0.25, looped: false, high_mm: 20.0 },
    Flow { id: "data-flow.center-to-center-2", reach: -0.25, looped: false, high_mm: 20.0 },
    Flow { id: "data-flow.loop-on-center", reach: -1.3, looped: true, high_mm: 5.0 },
    Flow { id: "data-flow.loop-on-center-2", reach: -1.0 / 1.3, looped: true, high_mm: 5.0 },
];

/// One arrow of Data Flow.
struct Flow {
    id: &'static str,
    /// How far the path reaches from the line of its ends, as a share of its length: above it where positive, below where negative.
    reach: f64,
    /// Whether the path is half an ellipse from end to end (a loop), and not a circular arc.
    looped: bool,
    /// The height of the frame, in millimetres of the master's paper.
    high_mm: f64,
}

fn flow(id: &str) -> Option<&'static Flow> {
    FLOWS.iter().find(|flow| flow.id == id)
}

/// Whether the master `id` is an arrow of Data Flow.
pub(super) fn holds(id: &str) -> bool {
    flow(id).is_some()
}

/// Draws the figure of the one-dimensional master `id`, in its own frame: x along the line, y across it.
pub(super) fn draw(id: &str, pen: &mut Pen) {
    // A bar along the line, as thick as the frame, with its pairs of points.
    if id == "uml-sequence.activation" {
        pen.path(rect());
        pairs(pen);
    }
    if let Some(flow) = flow(id) {
        pen.path(path(flow));
    }
}

/// Pair `j` (from 0) of an activation's points, one at each long side, is 0.25 `j` below the bar's upper end (the end of the line, at `Width`) while the bar reaches that far, else at that end.
fn pairs(pen: &mut Pen) {
    for at in 0..pen.facts.points.len() {
        let Ok(j) = u32::try_from(at / 2) else { break };
        let depth = mm(STEP_MM * f64::from(j));
        let across = if at % 2 == 0 { E::N(0.0) } else { h(1.0) };
        pen.point_at(at, f(format!("IF(Width-({depth})>=-0.000001,Width-({depth}),Width)")), across);
    }
}

/// The arc from the begin to the end through the point farthest from the line between them. A loop's ellipse has its axes on that line and across it, so its ratio is
/// half its width to its reach; an arc is a part of a circle.
fn path(flow: &Flow) -> Path {
    let side = if flow.reach < 0.0 { '-' } else { '+' };
    let farthest = f(format!("Height*0.5{side}Width*{}", crate::stencil::number_text(flow.reach.abs())));
    let ratio = if flow.looped { 0.5 / flow.reach.abs() } else { 1.0 };
    Path::from(E::N(0.0), h(0.5)).arc((w(1.0), h(0.5)), (w(0.5), farthest), E::N(ratio)).open()
}

/// The frame of an arrow of Data Flow along its ends, which the general frame builder gives a figure that has a height or words of its own.
pub(super) fn frame(facts: &Facts, units: Units, shape: &mut Shape) {
    if let Some(flow) = flow(facts.id) {
        figure::frame_along(facts, units, flow.high_mm, shape);
    }
}
