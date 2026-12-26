//! **The mercury switch with two lead pairs of the classic stencil**: level, as its drawing has it, while the Switch position row reads Center, and tilted to the side the row
//! names for Left and Right, with the mercury at the low end.

use super::drawn::at;
use super::kit::{Cv, P, Step};
use crate::stencil::maths::SameMaths;

/// The view box of the drawing, the middle of its capsule in it, and the tilt of the two other positions, in degrees.
const VIEW: (f64, f64) = (39.37, 4.92);
const MIDDLE: (f64, f64) = (19.685, 2.46);
const TILT: f64 = 8.0;
/// Each lead: the corner it comes from, its bend, and where it meets the level capsule.
const LEADS: [[(f64, f64); 3]; 4] = [
    [(0.0, 0.23), (6.0, 0.23), (11.8, 1.8)],
    [(0.0, 4.69), (6.0, 4.69), (11.8, 3.12)],
    [(39.37, 0.23), (33.37, 0.23), (27.57, 1.8)],
    [(39.37, 4.69), (33.37, 4.69), (27.57, 3.12)],
];
/// The paths of the drawing: its leads, its capsule and its mercury.
const PATHS: usize = 3;
/// The radius of the mercury: a round drop, which reads the same however the shape is turned.
const DROP: f64 = 1.35;

/// The level switch of the drawing and the two tilted ones; a row shows one of them.
pub(super) fn switch(c: &mut Cv) {
    let tilted = format!("OR({},{})", c.is("Position", "Left"), c.is("Position", "Right"));
    c.drawing((0..PATHS).map(|path| (path, tilted.clone())).collect());
    // The view box counts y downward, so the left end goes down for a negative angle.
    for (side, degrees, pool) in [("Left", -TILT, 16.0), ("Right", TILT, 23.37)] {
        let other = c.not_is("Position", side);
        tilted_switch(c, degrees, pool, &other);
    }
}

/// The switch turned `degrees` about the middle of its capsule, its mercury about `pool` along it, hidden while `formula` is true. The leads keep their corners.
fn tilted_switch(c: &mut Cv, degrees: f64, pool: f64, formula: &str) {
    let angle = degrees.to_radians();
    let (sin, cos) = (angle.same_sin(), angle.same_cos());
    let turned = |(x, y): (f64, f64)| {
        let (dx, dy) = (x - MIDDLE.0, y - MIDDLE.1);
        (MIDDLE.0 + dx * cos - dy * sin, MIDDLE.1 + dx * sin + dy * cos)
    };
    let place = |c: &Cv, point: (f64, f64)| at(c, VIEW, point);
    let leads = LEADS.map(|[corner, bend, end]| [place(c, corner), place(c, bend), place(c, turned(end))]);
    // The capsule's corners, from the upper left, and the middles of its two round ends.
    let [start, upper, right, lower, floor, left] =
        [(13.9, 0.29), (25.47, 0.29), (27.64, 2.46), (25.47, 4.63), (13.9, 4.63), (11.73, 2.46)].map(|point| place(c, turned(point)));
    let capsule = [Step::L(upper.0, upper.1), Step::A(right, lower), Step::L(floor.0, floor.1), Step::A(left, start)];
    c.hidden_when(formula, |c| {
        leads.iter().for_each(|lead| c.line(lead));
        c.run(start, &capsule);
    });
    // The mercury lies on the axis of the capsule, toward its low end.
    let low = MIDDLE.1 + (pool - MIDDLE.0) * sin / cos;
    let [west, up, east, down]: [P; 4] =
        [(pool - DROP, low), (pool, low - DROP), (pool + DROP, low), (pool, low + DROP)].map(|point| place(c, point));
    c.solid_run_when(formula, west, &[Step::A(up, east), Step::A(down, west)]);
}
