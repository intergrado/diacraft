//! The bends: their outline, strokes, box and ends, and the views of the quarter bends.

use std::f64::consts::FRAC_1_SQRT_2;

use super::figure::{Figure, Look, hub, run};
use super::path::{At, End, Length, Step, line, strokes};
use super::{sizes, views};
use crate::stencil::{Point, pt};

/// The cosine of 30 degrees, of 22.5 and of 11.25; the sine of 22.5.
const COS_30: f64 = 0.866_025_403_784_438_6;
const COS_22: f64 = 0.923_879_532_511_286_7;
const SIN_22: f64 = 0.382_683_432_365_089_8;
const COS_11: f64 = 0.980_785_280_403_230_4;

/// The four turns: 90, 60, 45 and 22.5 degrees.
pub(super) const QUARTER: Turn = Turn { cos: 0.0, sin: 1.0, half_tan: 1.0, half_cos: FRAC_1_SQRT_2, from_above: true };
pub(super) const SIXTH: Turn = Turn { cos: 0.5, sin: COS_30, half_tan: 0.577_350_269_189_625_7, half_cos: COS_30, from_above: false };
pub(super) const EIGHTH: Turn = Turn { cos: FRAC_1_SQRT_2, sin: FRAC_1_SQRT_2, half_tan: 0.414_213_562_373_095, half_cos: COS_22, from_above: false };
pub(super) const SIXTEENTH: Turn = Turn { cos: COS_22, sin: SIN_22, half_tan: 0.198_912_367_379_658, half_cos: COS_11, from_above: false };

/// A turn of a bend, by the numbers its figure takes: the cosine and the sine of the angle, and the tangent and the cosine of its half; and whether a
/// plan shows it from above too.
#[derive(Clone, Copy)]
pub(super) struct Turn {
    pub cos: f64,
    pub sin: f64,
    pub half_tan: f64,
    pub half_cos: f64,
    pub from_above: bool,
}

/// What makes a bend: its turn, the row of its distance from the centre to the bottom of a socket, and whether its hubs keep clear of each other
/// (a vent bend).
pub(super) struct Bend {
    pub turn: Turn,
    pub reach: &'static str,
    pub vent: bool,
}

/// Half of the outside of a bend's sockets at the place `at`, in inches.
const fn half_socket(bend: &Bend, at: usize) -> f64 {
    let whole = sizes::inches("D", at) + 2.0 * sizes::inches("W", at);
    let clear = 2.0 * sizes::inches(bend.reach, at) - 0.08;
    if bend.vent && clear < whole { clear * 0.5 } else { whole * 0.5 }
}

/// The size of a bend at the place `at`, in inches: what its box comes to.
pub(super) const fn size(bend: &Bend, at: usize) -> (f64, f64) {
    let (half, face) = (half_socket(bend, at), sizes::inches(bend.reach, at) + sizes::inches("S", at));
    let Turn { cos, sin, .. } = bend.turn;
    (face + face * cos + half * sin, half + face * sin + half * cos)
}

/// The two ends of a bend at the place `at`, as shares of its box: what a listing and the window's preview of a drop read.
pub(super) const fn places(bend: &Bend, at: usize) -> [Point; 2] {
    let (half, face) = (half_socket(bend, at), sizes::inches(bend.reach, at) + sizes::inches("S", at));
    let ((width, height), Turn { cos, sin, .. }) = (size(bend, at), bend.turn);
    [pt(1.0, half / height, 1.0, 0.0), pt(half * sin / width, (half + face * sin) / height, -cos, sin)]
}

/// The figure of a bend. The outlet looks along (1, 0) and the inlet along (-cos, sin) of its angle.
pub(super) fn figure(bend: &Bend) -> Figure {
    let Turn { cos, sin, half_tan, half_cos, from_above } = bend.turn;
    let half_hub = || Length::of("H") * 0.5;
    let half_pipe = || Length::of("D") * 0.5;
    let bottom = || Length::of("A");
    let face = || Length::of("A") + Length::of("S");
    // A place on the inlet's side: so far along its axis, and so far across it.
    let inlet = |along: Length, across: Length| -> At { (across.clone() * sin - along.clone() * cos, along * sin + across * cos) };
    // The radius of the centre line, and the bow of an arc of the bend's angle.
    let radius = || Length::of("A") * (1.0 / half_tan);
    let bow = |radius: Length| radius * (1.0 - half_cos);

    let mut outline = vec![Step::Mv((face(), -half_hub()))];
    outline.extend(line([(face(), half_hub()), (bottom(), half_hub()), (bottom(), half_pipe())]));
    outline.push(Step::Arc { to: inlet(bottom(), half_pipe()), bow: -bow(radius() - half_pipe()) });
    outline.extend(line([
        inlet(bottom(), half_hub()),
        inlet(face(), half_hub()),
        inlet(face(), -half_hub()),
        inlet(bottom(), -half_hub()),
        inlet(bottom(), -half_pipe()),
    ]));
    outline.push(Step::Arc { to: (bottom(), -half_pipe()), bow: bow(radius() + half_pipe()) });
    outline.extend(line([(bottom(), -half_hub()), (face(), -half_hub())]));

    let whole = hub("D", "N");
    let mut measures = run(if bend.vent { format!("MIN({whole},2*User.A-0.08*User.K)") } else { whole });
    measures.push(("A", sizes::read(bend.reach, "N")));
    let outlet = End { at: (face(), Length::ZERO), dir: (1.0, 0.0) };
    let mut views = Vec::new();
    if from_above {
        measures.extend(views::meeting("D"));
        // The inlet looks at the reader, and then away: it stands at `J` with no direction.
        let ends = vec![outlet.clone(), End { at: (Length::ZERO, Length::ZERO), dir: (0.0, 0.0) }];
        let arm = views::Arm { reach: "A", pipe: "D", hub: "H", socket: "S" };
        views = vec![views::one_arm(&arm, ends.clone()), views::away(ends)];
    }
    let side = Look {
        reach: [(face() * cos + half_hub() * sin).alone(), half_hub().alone(), face().alone(), (face() * sin + half_hub() * cos).alone()],
        outline,
        strokes: strokes([((bottom(), -half_hub()), (bottom(), half_hub())), (inlet(bottom(), -half_hub()), inlet(bottom(), half_hub()))]),
        ends: vec![outlet, End { at: inlet(face(), Length::ZERO), dir: (-cos, sin) }],
    };
    Figure { measures, side, views }
}
