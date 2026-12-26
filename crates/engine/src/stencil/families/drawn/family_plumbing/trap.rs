//! The P-trap: the inlet comes down, the pipe turns half round and up, and turns once more into the outlet.
//!
//! `J` is on the inlet's axis, level with the lowest point of the centre line; the outlet's axis is at the height `B`.

use super::figure::{Figure, Look, hub, run};
use super::path::{End, Length, Step, line, quarter_bow, strokes};
use super::{sizes, views};
use crate::stencil::{Point, pt};

/// The box of a P-trap of the place `at`, in inches: how far it goes from `J` to the left, down, to the right and up.
const fn reach(at: usize) -> [f64; 4] {
    let half = sizes::inches("D", at) * 0.5 + sizes::inches("W", at);
    let socket = sizes::inches("S", at);
    let (inlet, outlet) = (sizes::inches("RTR", at) + socket, sizes::inches("BTR", at) + half);
    [half, sizes::inches("D", at) * 0.5, sizes::inches("ATR", at) + socket, if inlet > outlet { inlet } else { outlet }]
}

/// The size of a P-trap of the place `at`, in inches.
pub(super) const fn size(at: usize) -> (f64, f64) {
    let [left, down, right, up] = reach(at);
    (left + right, down + up)
}

/// The two ends of a P-trap at the place `at`, as shares of its box: the outlet and the inlet.
pub(super) const fn places(at: usize) -> [Point; 2] {
    let [left, down, right, up] = reach(at);
    let (width, height) = (left + right, down + up);
    let inlet = sizes::inches("RTR", at) + sizes::inches("S", at);
    [pt(1.0, (down + sizes::inches("BTR", at)) / height, 1.0, 0.0), pt(left / width, (down + inlet) / height, 0.0, 1.0)]
}

/// The way round the trap: down the inlet, round the bottom, up the second leg, over into the outlet, and back along the inner side.
fn outline() -> Vec<Step> {
    let (hub_half, pipe) = (|| Length::of("H") * 0.5, || Length::of("D") * 0.5);
    // The half distance between the legs, and that between their axes.
    let (turn, across) = (|| Length::of("R"), || Length::of("R") * 2.0);
    let (end, outlet) = (|| Length::of("A"), || Length::of("B"));
    let face = || Length::of("A") + Length::of("S");
    // The radius of the turn into the outlet, and the height at which it begins.
    let (bend, start) = (|| Length::of("U"), || Length::of("B") - Length::of("U"));
    let mouth = || Length::of("R") + Length::of("S");
    let mut steps = vec![Step::Mv((-hub_half(), mouth()))];
    steps.extend([
        Step::Ln((-hub_half(), turn())),
        Step::Ln((-pipe(), turn())),
        Step::Arc { to: (across() + pipe(), turn()), bow: turn() + pipe() },
        Step::Ln((across() + pipe(), start())),
        Step::Arc { to: (across() + bend(), outlet() - pipe()), bow: -quarter_bow(bend() - pipe()) },
    ]);
    steps.extend(line([
        (end(), outlet() - pipe()),
        (end(), outlet() - hub_half()),
        (face(), outlet() - hub_half()),
        (face(), outlet() + hub_half()),
        (end(), outlet() + hub_half()),
        (end(), outlet() + pipe()),
        (across() + bend(), outlet() + pipe()),
    ]));
    steps.extend([
        Step::Arc { to: (across() - pipe(), start()), bow: quarter_bow(bend() + pipe()) },
        Step::Ln((across() - pipe(), turn())),
        Step::Arc { to: (pipe(), turn()), bow: -(turn() - pipe()) },
    ]);
    steps.extend(line([(hub_half(), turn()), (hub_half(), mouth()), (-hub_half(), mouth())]));
    steps
}

/// The figure of a P-trap. The inlet looks up and the outlet to the right.
pub(super) fn figure() -> Figure {
    let (hub_half, pipe) = (|| Length::of("H") * 0.5, || Length::of("D") * 0.5);
    let (turn, across) = (|| Length::of("R"), || Length::of("R") * 2.0);
    let (end, outlet) = (|| Length::of("A"), || Length::of("B"));
    let (face, mouth) = (|| Length::of("A") + Length::of("S"), || Length::of("R") + Length::of("S"));
    let mut measures = run(hub("D", "N"));
    measures.extend([
        ("R", sizes::read("RTR", "N")),
        ("A", sizes::read("ATR", "N")),
        ("B", sizes::read("BTR", "N")),
        ("U", "MIN(User.A-2*User.R,User.B-User.R)".to_owned()),
    ]);
    measures.extend(views::meeting("D"));
    let exit = End { at: (face(), outlet()), dir: (1.0, 0.0) };
    let side = Look {
        reach: [hub_half().alone(), pipe().alone(), face().alone(), format!("MAX({},{})", mouth().alone(), (outlet() + hub_half()).alone())],
        outline: outline(),
        strokes: strokes([
            ((-hub_half(), turn()), (hub_half(), turn())),
            ((end(), outlet() - hub_half()), (end(), outlet() + hub_half())),
            ((across() - pipe(), turn()), (across() + pipe(), turn())),
        ]),
        ends: vec![exit, End { at: (Length::ZERO, mouth()), dir: (0.0, 1.0) }],
    };
    // From above the inlet looks at the reader, and the outlet's arm points to the right at the height of `J`.
    let seen = vec![End { at: (face(), Length::ZERO), dir: (1.0, 0.0) }, End { at: (Length::ZERO, Length::ZERO), dir: (0.0, 0.0) }];
    let arm = views::Arm { reach: "A", pipe: "D", hub: "H", socket: "S" };
    Figure { measures, side, views: vec![views::one_arm(&arm, seen)] }
}
