//! The coupling and the reducer: the parts that join two ends in line.

use super::figure::{Figure, Look, branch, hub, run};
use super::path::{End, Length, Step, line, strokes};
use super::sizes;
use crate::stencil::{Point, pt};

/// The places of the first and the last size of a reducer's small end, and of the one it starts at.
pub(super) const SMALL_FROM: usize = 0;
pub(super) const SMALL_TO: usize = 5;
pub(super) const SMALL_START: usize = 2;

/// The two ends, the outlet on the right and the inlet on the left, which on a reducer is the small one.
pub(super) const PLACES: [Point; 2] = [pt(1.0, 0.5, 1.0, 0.0), pt(0.0, 0.5, -1.0, 0.0)];

/// The outside of a socket at the size of the place `at`, in inches.
const fn socket_outside(at: usize) -> f64 {
    sizes::inches("D", at) + 2.0 * sizes::inches("W", at)
}

/// The size of a coupling of the place `at`, in inches.
pub(super) const fn size(at: usize) -> (f64, f64) {
    (sizes::inches("BCP", at), socket_outside(at))
}

/// The size of a reducer from the place `at` to the smaller place `small`, in inches.
pub(super) const fn reducer_size(at: usize, small: usize) -> (f64, f64) {
    let gap = (sizes::inches("D", at) - sizes::inches("D", small)) * 0.5 + 0.25;
    (sizes::inches("S", small) + gap + sizes::inches("S", at), socket_outside(at))
}

/// Half of the outside of the run's hub, half of the box's width, and the two ends at its sides.
fn halves() -> (Length, Length, Vec<End>) {
    let (hub, half) = (Length::of("H") * 0.5, Length::of("L"));
    let ends = vec![End { at: (half.clone(), Length::ZERO), dir: (1.0, 0.0) }, End { at: (-half.clone(), Length::ZERO), dir: (-1.0, 0.0) }];
    (hub, half, ends)
}

/// The figure of a coupling: the hub over both sockets, with the ridge between them.
pub(super) fn figure() -> Figure {
    let (hub_half, half, ends) = halves();
    let mut measures = run(hub("D", "N"));
    measures.push(("L", format!("{}*0.5", sizes::read("BCP", "N"))));
    let corner = |x: f64, y: f64| (half.clone() * x, hub_half.clone() * y);
    let mut outline = vec![Step::Mv(corner(-1.0, -1.0))];
    outline.extend(line([corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0), corner(-1.0, -1.0)]));
    let side = Look {
        reach: [half.alone(), hub_half.alone(), half.alone(), hub_half.alone()],
        outline,
        strokes: strokes([((Length::ZERO, -hub_half.clone()), (Length::ZERO, hub_half))]),
        ends,
    };
    Figure { measures, side, views: Vec::new() }
}

/// The figure of a reducer: the small socket on the left, the taper, and the large one on the right.
pub(super) fn reducer() -> Figure {
    let (large, half, ends) = halves();
    let small = Length::of("HM") * 0.5;
    // Where the small socket ends and the large one begins.
    let near = -half.clone() + Length::of("SM");
    let far = near.clone() + Length::of("G");
    let mut measures = run(hub("D", "N"));
    measures.extend(branch(hub("DM", "M")));
    // The gap between the two sockets, which grows with the difference of the pipes, and half of the whole length.
    measures.extend([("G", "User.Delta+0.25*User.K".to_owned()), ("L", "(User.SM+User.G+User.S)*0.5".to_owned())]);
    let mut outline = vec![Step::Mv((-half.clone(), -small.clone()))];
    outline.extend(line([
        (near.clone(), -small.clone()),
        (far.clone(), -large.clone()),
        (half.clone(), -large.clone()),
        (half.clone(), large.clone()),
        (far.clone(), large.clone()),
        (near.clone(), small.clone()),
        (-half.clone(), small.clone()),
        (-half.clone(), -small.clone()),
    ]));
    let side = Look {
        reach: [half.alone(), large.alone(), half.alone(), large.alone()],
        outline,
        strokes: strokes([((near.clone(), -small.clone()), (near, small)), ((far.clone(), -large.clone()), (far, large))]),
        ends,
    };
    Figure { measures, side, views: Vec::new() }
}
