//! The cleanout and the cap: the parts that close an end. Each has one end, at the middle of its open face.

use super::figure::{Figure, Look, hub, run};
use super::path::{End, Length, Step, line, quarter_bow, strokes};
use super::{sizes, views};
use crate::stencil::{Point, pt};

/// The one end, at the middle of the lower side.
pub(super) const PLACE: Point = pt(0.5, 0.0, 0.0, -1.0);

/// The outside of a socket at the size of the place `at`, in inches.
const fn socket_outside(at: usize) -> f64 {
    sizes::inches("D", at) + 2.0 * sizes::inches("W", at)
}

/// The size of a cleanout of the place `at`, in inches.
pub(super) const fn cleanout_size(at: usize) -> (f64, f64) {
    (socket_outside(at), sizes::inches("LCL", at) + sizes::inches("PLG", at))
}

/// The size of a cap of the place `at`, in inches.
pub(super) const fn cap_size(at: usize) -> (f64, f64) {
    (socket_outside(at), sizes::inches("S", at) + sizes::inches("W", at))
}

/// The end of a part that closes an end, looking down.
fn open_face() -> End {
    End { at: (Length::ZERO, Length::ZERO), dir: (0.0, -1.0) }
}

/// The figure of a cleanout: the adapter outside its socket and the head of the plug on it.
pub(super) fn cleanout() -> Figure {
    let (hub_half, head) = (|| Length::of("H") * 0.5, || Length::of("P"));
    let (collar, top) = (|| Length::of("L"), || Length::of("L") + Length::of("E"));
    let mut outline = vec![Step::Mv((-hub_half(), Length::ZERO))];
    outline.extend(line([
        (hub_half(), Length::ZERO),
        (hub_half(), collar()),
        (head(), collar()),
        (head(), top()),
        (-head(), top()),
        (-head(), collar()),
        (-hub_half(), collar()),
        (-hub_half(), Length::ZERO),
    ]));
    let mut measures = run(hub("D", "N"));
    measures.extend([("L", sizes::read("LCL", "N")), ("E", sizes::read("PLG", "N")), ("P", "User.D*0.28".to_owned())]);
    let side = Look {
        reach: [hub_half().alone(), Length::ZERO.alone(), hub_half().alone(), top().alone()],
        outline,
        strokes: strokes([((-head(), collar()), (head(), collar()))]),
        ends: vec![open_face()],
    };
    // Seen from its end, the pipe looks at the reader: the end has no direction.
    let seen = End { dir: (0.0, 0.0), ..open_face() };
    Figure { measures, side, views: vec![views::plug_end(vec![seen])] }
}

/// The figure of a cap: the socket and the closed end, with rounded corners.
pub(super) fn cap() -> Figure {
    let hub_half = || Length::of("H") * 0.5;
    let (top, round) = (|| Length::of("L"), || Length::of("R"));
    let mut outline = vec![Step::Mv((-hub_half(), Length::ZERO))];
    outline.extend([
        Step::Ln((hub_half(), Length::ZERO)),
        Step::Ln((hub_half(), top() - round())),
        Step::Arc { to: (hub_half() - round(), top()), bow: quarter_bow(round()) },
        Step::Ln((-hub_half() + round(), top())),
        Step::Arc { to: (-hub_half(), top() - round()), bow: quarter_bow(round()) },
        Step::Ln((-hub_half(), Length::ZERO)),
    ]);
    let mut measures = run(hub("D", "N"));
    measures.extend([("L", format!("User.S+{}", sizes::read("W", "N"))), ("R", "MIN(User.H*0.125,User.L*0.5)".to_owned())]);
    // The mark of the socket's end, a quarter of its depth up.
    let mark = || Length::of("S") * 0.25;
    let side = Look {
        reach: [hub_half().alone(), Length::ZERO.alone(), hub_half().alone(), top().alone()],
        outline,
        strokes: strokes([((-hub_half(), mark()), (hub_half(), mark()))]),
        ends: vec![open_face()],
    };
    Figure { measures, side, views: Vec::new() }
}
