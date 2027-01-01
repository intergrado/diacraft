//! The figure of a UML lifeline: the head, which is a box or a stick man standing on it, the dashed stem down to the handle at its end,
//! the destruction cross at its lower end and the hundred points. Object lifeline and Actor lifeline are one figure: `User.ShowActor` chooses the head and
//! `User.ShowDestruction` shows the cross.
//!
//! The stem's dashes are rows of its own, not a line pattern, which would dash the head with it: a dash that would run past the foot stops there, and a stem longer than
//! [`DASHES`] of them ends in one solid run.

use super::forms::rect;
use super::{Man, Words, man};
use crate::stencil::family_general::figure::{E, Path, Pen, Seg, f, h, mm, w};

/// The 0.25 inches between two points of a lifeline, and between two pairs of an activation, on the master's paper, in millimetres.
pub(super) const STEP_MM: f64 = 6.35;

/// A dash of the stem and the dash with the gap after it, in millimetres of the master's paper (0.19 and 0.28 inches).
const DASH_MM: f64 = 4.826;
const PERIOD_MM: f64 = 7.112;

/// The dashes of a stem: 64 reach 17.9 inches down.
const DASHES: u8 = 64;

/// The side of the square that the destruction cross fills, in millimetres of the master's paper.
const CROSS_MM: f64 = 5.0;

/// Draws the head, the stem, the cross and the points of a lifeline. Both heads are drawn and the one that `User.ShowActor` does not ask for is hidden.
pub(super) fn draw(pen: &mut Pen) {
    pen.path(rect().open().unlined());
    pen.path(rect().hidden_when("User.ShowActor"));
    let first = pen.paths.len();
    man(pen, man_above_box());
    for path in pen.paths.iter_mut().skip(first) {
        path.hidden = Some("NOT(User.ShowActor)".to_owned());
    }
    // The stem's lower end is the handle's height.
    let foot = pen.hy(0);
    pen.path(dashed_stem(&foot));
    cross(pen, &foot);
    points(pen, &foot);
}

/// The text block: in the box the name wraps in it, and under the man it stays one line, past the box's sides when it is longer, so that it never climbs onto him.
pub(super) fn words() -> Words {
    Words::centred(
        ("Width*0.5".to_owned(), "Height*0.5".to_owned()),
        ("IF(User.ShowActor,MAX(Width,TEXTWIDTH(TheText)),Width)".to_owned(), "Height".to_owned()),
    )
}

/// The man that stands on the top edge of the box (the head of an actor lifeline): 14 mm tall and 7 mm wide on the master's paper, the name below him in the box.
fn man_above_box() -> Man {
    let (tall, wide) = (format!("({})", mm(14.0)), format!("({})", mm(7.0)));
    let r = format!("MIN({tall}*0.12,{wide}*0.3)");
    let arms = format!("Height+{tall}*0.45+0.7*({tall}*0.55-2*{r})");
    let (left, right) = (format!("Width*0.5-{wide}*0.5"), format!("Width*0.5+{wide}*0.5"));
    Man {
        head: ((w(0.5), f(format!("Height+{tall}-{r}"))), f(r.clone())),
        neck: (w(0.5), f(format!("Height+{tall}-2*{r}"))),
        hip: (w(0.5), f(format!("Height+{tall}*0.45"))),
        arms: ((f(left.clone()), f(arms.clone())), (f(right.clone()), f(arms))),
        feet: ((f(left), h(1.0)), (f(right), h(1.0))),
    }
}

/// The destruction cross: two strokes, corner to corner of a square whose middle is the stem's lower end (`foot`).
fn cross(pen: &mut Pen, foot: &str) {
    let half = mm(CROSS_MM * 0.5);
    let (left, right) = (f(format!("Width*0.5-{half}")), f(format!("Width*0.5+{half}")));
    let (low, high) = (f(format!("{foot}-{half}")), f(format!("{foot}+{half}")));
    for (from, to) in [(low.clone(), high.clone()), (high, low)] {
        pen.path(Path::from(left.clone(), from).line(right.clone(), to).open().hidden_when("NOT(User.ShowDestruction)"));
    }
}

/// The stem from the box's lower edge to `foot`, the handle's height, as dashes. A foot above the box's lower edge is one run up to it.
fn dashed_stem(foot: &str) -> Path {
    // The height `along` inches down the stem, and no lower than the foot.
    let at = |millimetres: f64| {
        let along = mm(millimetres);
        f(format!("IF({foot}<0,MAX({foot},-({along})),{foot})"))
    };
    let mut stem = Path::from(w(0.5), E::N(0.0)).line(w(0.5), at(DASH_MM)).open();
    for k in 1..DASHES {
        let start = PERIOD_MM * f64::from(k);
        stem.segs.push(Seg::Move(w(0.5), at(start)));
        stem.segs.push(Seg::Line(w(0.5), at(start + DASH_MM)));
    }
    // What is left below the last dash.
    stem.segs.push(Seg::Move(w(0.5), at(PERIOD_MM * f64::from(DASHES))));
    stem.segs.push(Seg::Line(w(0.5), f(foot.to_owned())));
    stem
}

/// Point `k` (from 1) stands 0.25 `k` below the box while the stem reaches that far, else at the stem's top: never below `foot` and never above the box's lower edge.
fn points(pen: &mut Pen, foot: &str) {
    for (at, k) in (0..pen.facts.points.len()).zip(1_u32..) {
        let depth = mm(STEP_MM * f64::from(k));
        pen.point_at(at, w(0.5), f(format!("IF({foot}<=0.000001-({depth}),-({depth}),0)")));
    }
}
