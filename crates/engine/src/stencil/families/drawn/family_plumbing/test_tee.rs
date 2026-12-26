//! The test tee: a run with a branch that ends in the head of a plug.

use super::figure::{Figure, Look, hub, run};
use super::path::{End, Length, Step, line, strokes};
use super::{sizes, views};
use crate::stencil::{Point, pt};

/// The box of a test tee of the place `at`, in inches: how far it goes from the crossing of the axes to the left, down, to the right and up.
const fn reach(at: usize) -> [f64; 4] {
    let half = sizes::inches("D", at) * 0.5 + sizes::inches("W", at);
    let end = sizes::inches("BTT", at) * 0.5 + sizes::inches("S", at);
    [half, end, sizes::inches("ATT", at) + sizes::inches("PLG", at), end]
}

/// The size of a test tee of the place `at`, in inches: what its box comes to.
pub(super) const fn size(at: usize) -> (f64, f64) {
    let [left, down, right, up] = reach(at);
    (left + right, down + up)
}

/// The two ends of a test tee at the place `at`, as shares of its box: the branch holds the plug and has none.
pub(super) const fn places(at: usize) -> [Point; 2] {
    let [left, _, right, _] = reach(at);
    let across = left / (left + right);
    [pt(across, 0.0, 0.0, -1.0), pt(across, 1.0, 0.0, 1.0)]
}

/// The figure of a test tee. The run stands upright with its outlet below, and the plug looks to the right.
pub(super) fn figure() -> Figure {
    let (half_hub, half_pipe) = (|| Length::of("H") * 0.5, || Length::of("D") * 0.5);
    let (half_run, end) = (|| Length::of("V"), || Length::of("V") + Length::of("S"));
    // Half of the branch's hub, and the half width of the plug's head.
    let (collar, head) = (|| Length::of("G"), || Length::of("P"));
    let (face, out) = (|| Length::of("A"), || Length::of("A") + Length::of("E"));
    let mut outline = vec![Step::Mv((-half_hub(), -end()))];
    outline.extend(line([
        (half_hub(), -end()),
        (half_hub(), -half_run()),
        (half_pipe(), -half_run()),
        (half_pipe(), -collar()),
        (face(), -collar()),
        (face(), -head()),
        (out(), -head()),
        (out(), head()),
        (face(), head()),
        (face(), collar()),
        (half_pipe(), collar()),
        (half_pipe(), half_run()),
        (half_hub(), half_run()),
        (half_hub(), end()),
        (-half_hub(), end()),
        (-half_hub(), half_run()),
        (-half_pipe(), half_run()),
        (-half_pipe(), -half_run()),
        (-half_hub(), -half_run()),
        (-half_hub(), -end()),
    ]));

    let mut measures = run(hub("D", "N"));
    measures.extend([
        ("V", format!("{}*0.5", sizes::read("BTT", "N"))),
        ("G", "MIN(User.H*0.5,User.V-0.04*User.K)".to_owned()),
        ("A", sizes::read("ATT", "N")),
        ("E", sizes::read("PLG", "N")),
        ("P", "User.D*0.28".to_owned()),
    ]);
    measures.extend(views::meeting("D"));
    let nowhere = || End { at: (Length::ZERO, Length::ZERO), dir: (0.0, 0.0) };
    let side = Look {
        reach: [half_hub().alone(), end().alone(), out().alone(), end().alone()],
        outline,
        strokes: strokes([
            ((-half_hub(), -half_run()), (half_hub(), -half_run())),
            ((-half_hub(), half_run()), (half_hub(), half_run())),
            ((face(), -head()), (face(), head())),
            ((half_pipe(), -collar()), (half_pipe(), collar())),
        ]),
        ends: vec![End { at: (Length::ZERO, -end()), dir: (0.0, -1.0) }, End { at: (Length::ZERO, end()), dir: (0.0, 1.0) }],
    };
    Figure { measures, side, views: vec![views::plugged(vec![nowhere(), nowhere()])] }
}
