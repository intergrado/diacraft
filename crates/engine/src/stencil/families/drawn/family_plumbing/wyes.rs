//! The wyes: their outline, strokes, box and ends.

use std::f64::consts::{FRAC_1_SQRT_2, SQRT_2};

use super::figure::{Figure, Look, branch, hub, run};
use super::path::{At, End, Length, Step, line, mirrored, strokes};
use super::sizes;
use crate::stencil::{Point, pt};

/// The box of a wye whose run and branches are of the place `at`, in inches: how far it goes from the crossing of the axes to the left, down, to the
/// right and up; and the middle of the branch's face, as far across as up.
const fn reach(double: bool, at: usize) -> ([f64; 4], f64) {
    let socket = sizes::inches("S", at);
    let half = sizes::inches("D", at) * 0.5 + sizes::inches("W", at);
    let face = (sizes::inches("CWY", at) + socket) * FRAC_1_SQRT_2;
    let side = face + half * FRAC_1_SQRT_2;
    let lower = sizes::inches("BWY", at);
    let head = sizes::inches("AWY", at) - lower + socket;
    ([if double { side } else { half }, lower + socket, side, if head < side { side } else { head }], face)
}

/// The size of a wye whose run and branches are of the place `at`, in inches: what its box comes to.
pub(super) const fn size(double: bool, at: usize) -> (f64, f64) {
    let ([left, down, right, up], _) = reach(double, at);
    (left + right, down + up)
}

/// The ends of a wye at the place `at`, as shares of its box, the fourth being the left branch of a double one: what a listing and the window's
/// preview of a drop read.
pub(super) const fn places(double: bool, at: usize) -> [Point; 4] {
    let ([left, down, right, up], face) = reach(double, at);
    let (width, height) = (left + right, down + up);
    let head = sizes::inches("AWY", at) + 2.0 * sizes::inches("S", at);
    [
        pt(left / width, 0.0, 0.0, -1.0),
        pt(left / width, head / height, 0.0, 1.0),
        pt((left + face) / width, (down + face) / height, FRAC_1_SQRT_2, FRAC_1_SQRT_2),
        pt((left - face) / width, (down + face) / height, -FRAC_1_SQRT_2, FRAC_1_SQRT_2),
    ]
}

/// A place on the branch's side: so far along its axis, which goes up at 45 degrees, and so far across it to the right.
fn on_branch(along: Length, across: Length) -> At {
    ((along.clone() + across.clone()) * FRAC_1_SQRT_2, (along - across) * FRAC_1_SQRT_2)
}

/// The right side, from the run's lower socket to its upper one.
fn right() -> Vec<Step> {
    let (half_hub, half_pipe) = (|| Length::of("H") * 0.5, || Length::of("D") * 0.5);
    let (half_branch, half_socket) = (|| Length::of("DM") * 0.5, || Length::of("HM") * 0.5);
    let (bottom, top) = (|| -Length::of("B"), || Length::of("A") - Length::of("B"));
    let (clear, face) = (|| Length::of("Clear"), || Length::of("C") + Length::of("SM"));
    line([
        (half_hub(), bottom()),
        (half_pipe(), bottom()),
        (half_pipe(), half_pipe() - half_branch() * SQRT_2),
        on_branch(clear(), half_branch()),
        on_branch(clear(), half_socket()),
        on_branch(face(), half_socket()),
        on_branch(face(), -half_socket()),
        on_branch(clear(), -half_socket()),
        on_branch(clear(), -half_branch()),
        (half_pipe(), half_pipe() + half_branch() * SQRT_2),
        (half_pipe(), top()),
        (half_hub(), top()),
    ])
}

/// The figure of a wye, with one branch or one on each side. The run stands upright with its outlet below.
pub(super) fn figure(double: bool) -> Figure {
    let half_hub = || Length::of("H") * 0.5;
    let half_socket = || Length::of("HM") * 0.5;
    let (bottom, top) = (|| -Length::of("B"), || Length::of("A") - Length::of("B"));
    let (foot, head) = (|| -Length::of("B") - Length::of("S"), || Length::of("A") - Length::of("B") + Length::of("S"));
    // The middle of the branch's face, and how far its hub goes past it, across and up alike.
    let face = || Length::of("Z");
    let side = || Length::of("Z") + half_socket() * FRAC_1_SQRT_2;

    let right = right();
    let left = if double {
        mirrored(&right)
    } else {
        let half_pipe = || Length::of("D") * 0.5;
        line([(-half_hub(), top()), (-half_pipe(), top()), (-half_pipe(), bottom()), (-half_hub(), bottom())])
    };
    let mut outline = vec![Step::Mv((-half_hub(), foot())), Step::Ln((half_hub(), foot()))];
    outline.extend(right);
    outline.extend(line([(half_hub(), head()), (-half_hub(), head())]));
    outline.extend(left);
    outline.push(Step::Ln((-half_hub(), foot())));

    let ring = (on_branch(Length::of("Clear"), -half_socket()), on_branch(Length::of("Clear"), half_socket()));
    let mirror = |(x, y): At| (-x, y);
    let mut across: Vec<(At, At)> =
        vec![((-half_hub(), bottom()), (half_hub(), bottom())), ((-half_hub(), top()), (half_hub(), top())), ring.clone()];
    let mut ends = vec![
        End { at: (Length::ZERO, foot()), dir: (0.0, -1.0) },
        End { at: (Length::ZERO, head()), dir: (0.0, 1.0) },
        End { at: (face(), face()), dir: (FRAC_1_SQRT_2, FRAC_1_SQRT_2) },
    ];
    if double {
        across.push((mirror(ring.0), mirror(ring.1)));
        ends.push(End { at: (-face(), face()), dir: (-FRAC_1_SQRT_2, FRAC_1_SQRT_2) });
    }

    let mut measures = run(hub("D", "N"));
    measures.extend(branch(hub("DM", "M")));
    measures.extend([
        ("A", sizes::read("AWY", "M")),
        ("B", format!("{}-User.Delta", sizes::read("BWY", "M"))),
        ("C", format!("{}+User.Delta*{SQRT_2}", sizes::read("CWY", "M"))),
        // Where the branch's hub begins, clear of the run's.
        ("Clear", format!("MAX(User.C,(User.H*0.5+0.04*User.K)*{SQRT_2}+User.HM*0.5)")),
        ("Z", format!("(User.C+User.SM)*{FRAC_1_SQRT_2}")),
    ]);
    let look = Look {
        reach: [
            if double { side() } else { half_hub() }.alone(),
            (-foot()).alone(),
            side().alone(),
            format!("MAX({},{})", head().alone(), side().alone()),
        ],
        outline,
        strokes: strokes(across),
        ends,
    };
    Figure { measures, side: look, views: Vec::new() }
}
